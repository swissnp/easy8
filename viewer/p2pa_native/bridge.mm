#define __STDC_WANT_LIB_EXT1__ 1
// Out-of-process adapter for the Apple Silicon Easy7 8.20 P2P(A) plugin.
// Use only the installed vendor runtime. The SDK initializes its own profile.
#import <Foundation/Foundation.h>
#include <dlfcn.h>
#include <unistd.h>
#include <fcntl.h>
#include <sys/stat.h>
#include <sys/resource.h>
#include <arpa/inet.h>
#include <atomic>
#include <cstdio>
#include <functional>
#include <map>
#include <memory>
#include <mutex>
#include <string>
using namespace std;
using Fields = map<string,string>;
using TaskCB = function<void(string,int,string,Fields)>;
using StreamCB = function<int(const string&,long long,const char*,int,const string&)>;

// Easy7's pre-3.8 basic_json ABI. Only borrow a string map during ExecuteAsyncTask.
// The plugin takes a synchronous deep copy before queuing the task.
struct Value { uint64_t tag = 0; const void* data = nullptr; };
static_assert(sizeof(Value)==16 && sizeof(string)==24);
using Execute = void (*)(int, const Value&, const string&);
static Execute execute;
static void task(int op, const string& id, const Fields& args={}) {
    map<string,Value> values;
    for(auto& [k,v]:args) values.emplace(k,Value{3,&v});
    execute(op,{1,&values},id);
}
static FILE* out;
static mutex writer;
static void packet(uint32_t slot,const void* data,size_t len) {
    lock_guard<mutex> lock(writer);
    uint32_t h[]={htonl(slot),htonl(uint32_t(len))};
    if(fwrite(h,1,sizeof h,out)!=sizeof h || fwrite(data,1,len,out)!=len || fflush(out)) _exit(1);
}
static void control(NSDictionary* obj) {
    NSData* bytes=[NSJSONSerialization dataWithJSONObject:obj options:0 error:nil];
    if(bytes) packet(0,bytes.bytes,bytes.length);
}
[[noreturn]] static void fail(NSString* error) {
    control(@{@"error":error});
    _exit(2);
}
static void* library(const char* name) {
    auto p=dlopen((string("../Frameworks/")+name).c_str(),RTLD_NOW|RTLD_LOCAL);
    if(!p) fail(@"Easy7 VMS 8.20 for Apple Silicon is required.");
    return p;
}
template<typename F> static F symbol(void* lib,const char* name) {
    auto p=dlsym(lib,name);
    if(!p) fail(@"This version of the Easy7 P2P(A) plugin is incompatible.");
    return reinterpret_cast<F>(p);
}
static atomic<bool> ready(false), authenticated(false);
static void callback(string id,int code,string body,Fields fields) {
    @autoreleasepool {
        if(id=="probe") {
            ready=true;
        } else if(id=="login") {
            authenticated=code==200;
            control(@{@"login":@(code)});
        } else if(id=="list") {
            // Easy7 puts its recorder array in the callback's devlist field.
            // The body is typically just a status message.
            auto list=fields.find("devlist");
            if(list!=fields.end()) body=std::move(list->second);
            if((code!=200 && code!=0) || body.empty() || body.size()>4*1024*1024) {
                control(@{@"listError":@(code)});
                return;
            }
            NSData* bytes=[NSData dataWithBytes:body.data() length:body.size()];
            NSObject* obj=[NSJSONSerialization JSONObjectWithData:bytes options:0 error:nil];
            if([obj isKindOfClass:[NSArray class]] || [obj isKindOfClass:[NSDictionary class]])
                control(@{@"devices":obj});
            else control(@{@"listError":@(-1)});
        }
    }
}

// HostBasic has a virtual destructor followed by enable_shared_from_this.
// Bind the factory result to an owner before asking it to create channels.
struct Host : enable_shared_from_this<Host> { virtual ~Host()=default; };
struct Channel;
using Channels=map<string,shared_ptr<Channel>>;
struct Feed {
    shared_ptr<Channel> channel;
    int connection;
    string host, camera;
    int stream;
    bool awaitingRoute=false;
};
static map<string,shared_ptr<Host>> hosts;
static map<int,Feed> feeds;
static mutex routes;
static void* plugin;
struct User {void* vtable; string server;};
static User* user;
// Easy7 AEx delivers a 32-byte TD frame header followed by the elementary stream.
static int media(const string& meta,long long n,const char* data,int,const string&) {
    @autoreleasepool {
        if(!data || n<=32 || n>4*1024*1024 || meta.size()>65536) return 0;
        NSData* json=[NSData dataWithBytesNoCopy:(void*)meta.data() length:meta.size() freeWhenDone:NO];
        NSDictionary* obj=[NSJSONSerialization JSONObjectWithData:json options:0 error:nil];
        if(![obj isKindOfClass:[NSDictionary class]] || ![obj[@"__type__"] isEqual:@"data"] ||
           ![obj[@"connectId"] isKindOfClass:[NSNumber class]] ||
           ![obj[@"hostId"] isKindOfClass:[NSString class]] ||
           ![obj[@"channelId"] isKindOfClass:[NSString class]]) return 0;
        int slot=0;
        {
            lock_guard<mutex> guard(routes);
            for(auto& [key,f]:feeds) {
                if(f.connection==[obj[@"connectId"] longLongValue] && f.host==[obj[@"hostId"] UTF8String] &&
                   f.camera==[obj[@"channelId"] UTF8String]) {slot=key;break;}
            }
        }
        if(!slot) return 0;
        uint32_t size;
        memcpy(&size,data+20,4);
        if((data[8]==0 || data[8]==1) && size && size<=uint64_t(n-32)) packet(slot,data+32,size);
    }
    return 0;
}
static void subscribe() {
    // The SDK owns this process's local RPC server. Its ID follows the user vtable.
    user=*symbol<User**>(plugin,"_ZZN13CLS_SingletonI12CLS_P2PAUserE11GetInstanceEvE9pInstance");
    if(!user || user->server.empty()) fail(@"Easy7 stream service unavailable.");
    auto reg=symbol<void(*)(const string&,const StreamCB&)>(library("libNvRpc.dylib"),"SetStreamCallback");
    reg(user->server,media);
}
static void stop(int slot) {
    unique_lock<mutex> guard(routes);
    auto it=feeds.find(slot);
    if(it==feeds.end()) return;
    auto feed=it->second;
    feeds.erase(it);
    guard.unlock();
    symbol<void(*)(Channel*,int)>(plugin,"_ZN15CLS_P2PAChannel8StopPlayEi")(feed.channel.get(),feed.connection);
}
// Establish the recorder session after discovery. Never open a camera here.
static shared_ptr<Host> prepareHost(const string& iot) {
    if(!authenticated || iot.empty()) return {};
    auto& host=hosts[iot];
    if(!host) {
        auto factory=symbol<Host*(*)(const string&)>(plugin,"CreateHost");
        host.reset(factory(iot));
        if(!host) return {};
        auto init=symbol<void(*)(Host*,const Fields&)>(plugin,"_ZN12CLS_P2PAHost4InitERKNSt3__13mapINS0_12basic_stringIcNS0_11char_traitsIcEENS0_9allocatorIcEEEES7_NS0_4lessIS7_EENS5_INS0_4pairIKS7_S7_EEEEEE");
        init(host.get(),{{"iotId",iot},{"hostId",iot}});
        // Route replies use the SDK user registry. The standalone adapter
        // doesn't run Easy7's GUI task pool, so register our host explicitly.
        using Bind=void(*)(User*,const string&,const shared_ptr<Host>&);
        symbol<Bind>(plugin,"_ZN12CLS_P2PAUser13BindHostBasicERKNSt3__112basic_stringIcNS0_11char_traitsIcEENS0_9allocatorIcEEEERKNS0_10shared_ptrI13CLS_HostBasicEE")(user,iot,host);
        symbol<void(*)(Host*)>(plugin,"_ZN12CLS_P2PAHost9LoginHostEv")(host.get());
    }
    return host;
}
static void play(int slot,string iot,string cid,int num,int stream) {
    if(!authenticated || slot<=0 || iot.empty() || cid.empty() || num<0 || num>256 || stream<0 || stream>1) {
        control(@{@"failed":@(slot)});
        return;
    }
    stop(slot);
    auto host=prepareHost(iot);
    if(!host) {control(@{@"failed":@(slot)});return;}
    auto add=symbol<int(*)(Host*,int,const string&,const Fields&)>(plugin,"_ZN12CLS_P2PAHost18AddOrUpdateChannelEiRKNSt3__112basic_stringIcNS0_11char_traitsIcEENS0_9allocatorIcEEEERKNS0_3mapIS6_S6_NS0_4lessIS6_EENS4_INS0_4pairIS7_S6_EEEEEE");
    auto all=symbol<void(*)(Host*,Channels&)>(plugin,"_ZN12CLS_P2PAHost13GetAllChannelERNSt3__13mapINS0_12basic_stringIcNS0_11char_traitsIcEENS0_9allocatorIcEEEENS0_10shared_ptrI16CLS_ChannelBasicEENS0_4lessIS7_EENS5_INS0_4pairIKS7_SA_EEEEEE");
    Channels channels;
    all(host.get(),channels);
    if(!channels.count(cid)) {
        add(host.get(),num,cid,{{"iotId",cid},{"status","1"}});
        all(host.get(),channels);
    }
    auto ch=channels[cid];
    if(!ch) {control(@{@"failed":@(slot)}); return;}
    auto start=symbol<long long(*)(Channel*,void*,const Fields&)>(plugin,"_ZN15CLS_P2PAChannel9StartPlayEPvRKNSt3__13mapINS1_12basic_stringIcNS1_11char_traitsIcEENS1_9allocatorIcEEEES8_NS1_4lessIS8_EENS6_INS1_4pairIKS8_S8_EEEEEE");
    auto connection=start(ch.get(),nullptr,{{"Type",to_string(stream)},{"ChannelId",cid}});
    if(connection<0 || connection>INT_MAX) {control(@{@"failed":@(slot)});return;}
    lock_guard<mutex> guard(routes);
    feeds.emplace(slot,Feed{ch,int(connection),iot,cid,stream});
}
// Easy7 8.20's GetPlayLinkType queries the main player only. AEx reduces the
// answer to a relay flag. Never interpret a new channel's default zero as direct.
static void route(int slot,bool refresh) {
    auto it=feeds.find(slot);
    int value=-1;
    if(it!=feeds.end() && it->second.stream==0) {
        auto ch=it->second.channel.get();
        using PlayControl=int(*)(Channel*,int,int,const Fields&,const string&);
        auto cmd=symbol<PlayControl>(plugin,"_ZN15CLS_P2PAChannel11PlayControlEiiRKNSt3__13mapINS0_12basic_stringIcNS0_11char_traitsIcEENS0_9allocatorIcEEEES7_NS0_4lessIS7_EENS5_INS0_4pairIKS7_S7_EEEEEERSB_");
        string result;
        if(refresh) {
            // Reset the local status cache to unknown before the asynchronous query.
            cmd(ch,-1,10094,{{"ConnectType","-1"}},result);
            it->second.awaitingRoute=cmd(ch,-1,10093,{},result)==-1;
            if(it->second.awaitingRoute)
                symbol<void(*)(Channel*)>(plugin,"_ZN15CLS_P2PAChannel15GetPlayLinkTypeEv")(ch);
        } else if(it->second.awaitingRoute) {
            value=cmd(ch,-1,10093,{},result);
            it->second.awaitingRoute=false;
        }
    }
    if(!refresh) control(@{@"slot":@(slot),@"route":@(value==0 || value==1 ? value : -1)});
}
static void init() {
    auto p=library("libNvParam.dylib");
    plugin=library("libP2PSDK_A.dylib");
    auto set=symbol<void(*)(const string&,const string&,const string&,bool,const string&)>(p,"SetParam");
    auto get=symbol<string(*)(const string&,const string&,const string&)>(p,"GetParam");
    execute=symbol<Execute>(plugin,"ExecuteAsyncTask");
    auto reg=symbol<void(*)(const TaskCB&)>(plugin,"SetExecuteAsyncTaskCallBackFun");
    symbol<void(*)()>(p,"Init")();
    if(!symbol<bool(*)()>(p,"IsInit")()) fail(@"Easy7 P2P(A) profile is unavailable.");
    int base=40000+arc4random_uniform(20000);
    for(auto& [k,v]:Fields{{"AExClientName","ChOneAEx"},{"EasyServerIP","127.0.0.1"},
                           {"EasyServerPort",to_string(base)},{"EasyServerStreamPort",to_string(base+1)},
                           {"AExServerPort",to_string(base+2)}}) {
        set("SystemConfig",k,v,false,"");
        if(get("SystemConfig",k,"")!=v) fail(@"Unable to configure the isolated P2P(A) helper.");
    }
    reg(callback);
    task(63,"init");
    // Keep the startup deadline while waking promptly on the SDK callback.
    for(int tick=1; tick<=360 && !ready; ++tick) {
        usleep(50000);
        if(!ready && tick%40==20) task(17,"probe");
    }
    if(!ready) fail(@"Easy7 helper did not start. Check Rosetta and the Easy7 installation.");
    subscribe();
    control(@{@"ready":@YES});
}
int main(int argc, char** argv) {
    @autoreleasepool {
        const bool directOnly=argc==2 && string(argv[1])=="--direct-only";
        if(argc!=1 && !directOnly) return 1;
        rlimit noCore={0,0};
        setrlimit(RLIMIT_CORE,&noCore);
        umask(0077);
        out=fdopen(fcntl(STDOUT_FILENO,F_DUPFD_CLOEXEC,3),"wb");
        if(!out) return 1;
        freopen("/dev/null","w",stdout);
        freopen("/dev/null","w",stderr);
        int input=fcntl(STDIN_FILENO,F_DUPFD_CLOEXEC,3);
        freopen("/dev/null","r",stdin);
        FILE* in=fdopen(input,"r");
        if(!in) return 1;
        init();
        char buf[16384];
        while(fgets(buf,sizeof buf,in)) @autoreleasepool {
            NSData* bytes=[NSData dataWithBytes:buf length:strlen(buf)];
            memset_s(buf,sizeof buf,0,sizeof buf);
            NSDictionary* req=[NSJSONSerialization JSONObjectWithData:bytes options:0 error:nil];
            if(![req isKindOfClass:[NSDictionary class]]) break;
            NSString* op=req[@"op"];
            if([op isEqual:@"login"]) {
                Fields args;
                for(NSString* k in @[@"UserName",@"PassWord",@"CountryCode",@"Url",@"LocalProxyLimit"])
                    args[k.UTF8String]=[req[k] isKindOfClass:[NSString class]]?[req[k] UTF8String]:"";
                task(15,"login",args);
                auto& pw=args["PassWord"];
                memset_s(pw.data(),pw.size(),0,pw.size());
            } else if([op isEqual:@"list"]) task(17,"list");
            else if([op isEqual:@"prepare"]) {
                if([req[@"host"] isKindOfClass:[NSString class]]) prepareHost([req[@"host"] UTF8String]);
            }
            else if([op isEqual:@"play"]) {
                if([req[@"allowRelay"] isEqual:@(!directOnly)] &&
                   [req[@"host"] isKindOfClass:[NSString class]] && [req[@"channel"] isKindOfClass:[NSString class]])
                    play([req[@"slot"] intValue],[req[@"host"] UTF8String],[req[@"channel"] UTF8String],
                         [req[@"number"] intValue],[req[@"stream"] intValue]);
                else control(@{@"failed":@([req[@"slot"] intValue])});
            }
            else if([op isEqual:@"stop"]) stop([req[@"slot"] intValue]);
            else if([op isEqual:@"refreshRoute"]) route([req[@"slot"] intValue],true);
            else if([op isEqual:@"readRoute"]) route([req[@"slot"] intValue],false);
            else if([op isEqual:@"quit"]) break;
        }
        alarm(5);
        while(!feeds.empty()) stop(feeds.begin()->first);
        if(authenticated) {task(16,"logout"); usleep(350000);}
        task(21,"shutdown");
        _exit(0);
    }
}
