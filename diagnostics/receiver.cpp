#include <arpa/inet.h>
#include <atomic>
#include <cstdio>
#include <cstring>
#include <iostream>
#include <string>
#include <unistd.h>
#include "NetSdkClient.h"
#include <dlfcn.h>
#include <cstdlib>

static void notify(int, long param, void*, void*) {
    int type=param&0xffff;
    if(type==7 || type==14 || type==15 || type==16 || type==268)
        fprintf(stdout,"SDK_EVENT %d\n",type),fflush(stdout);
}
static std::atomic<unsigned long long> received{0};
static void countData(unsigned, unsigned char*, int len, void*) {
    if (len > 0) received += len;
}
template<size_t N> bool input(char (&dst)[N]) {
    std::string s;
    if (!std::getline(std::cin,s) || s.empty() || s.size()>=N ||
        s.find('\0') != std::string::npos) return false;
    std::memcpy(dst,s.data(),s.size());
    return true;
}
struct Session {
    int id = -1;
    ~Session() {
        if (id >= 0) NetClient_Logoff(id);
        NetClient_Cleanup();
    }
};
int main(int argc, char** argv) {
    ActiveNetWanInfo wan{};
    wan.iSize=sizeof wan;
    in_addr addr{};
    int port=0;
    char extra;
    bool registrationOnly=argc==4 && std::strcmp(argv[3],"--registration-only")==0;
    if((argc!=3 && !registrationOnly) || inet_pton(AF_INET,argv[1],&addr)!=1 ||
       std::sscanf(argv[2],"%5d%c",&port,&extra)!=1 || port<1024 || port>65535) {
        std::cerr<<"Usage: probe VPS_IPV4 PORT [--registration-only] < protected-input\n";
        return 2;
    }
    std::strcpy(wan.cWanIP,argv[1]);
    wan.iWanPort=port;
    LogonActiveServer login{};
    login.iSize=sizeof login;
    if(!input(login.cProductID)||(!registrationOnly && (!input(login.cUserName)||!input(login.cUserPwd)))){
        std::cerr<<"Missing or oversized device ID or credentials\n";
        return 2;
    }
    if(NetClient_Startup_V4(registrationOnly?port:0,0,0)!=0) return 3;
    Session session;
    if(NetClient_SetNotifyFunction_V4(notify,nullptr,nullptr,nullptr,nullptr)!=0)return 15;
    if(!registrationOnly && NetClient_SetPort(port,0)!=0) return 10;
    if(NetClient_SetDsmConfig(DSM_CMD_SET_NET_WAN_INFO,&wan,sizeof wan)!=0) return 4;
    if(registrationOnly) {
        bool control=std::getenv("BASELINE")!=nullptr;
        if(!control){
            void *h=dlopen("libregserver.so",RTLD_NOLOAD|RTLD_NOW);
            if(!h)return 16;
            auto setMode=reinterpret_cast<int(*)(int,void*,int)>(dlsym(h,"Reg_SetWorkMode"));
            int mode=1;
            if(!setMode || setMode(1,&mode,sizeof mode)!=0)return 17;
            std::cout<<"DIRECTORY_ROLE 1"<<std::endl;
        }
        DsmOnline online{};
        online.iSize=sizeof online;
        std::strcpy(online.cProductID,login.cProductID);
        for(int i=0;i<65;++i){
            if(!NetClient_GetDsmRegstierInfo(DSM_CMD_GET_ONLINE_STATE,&online,sizeof online) && online.iOnline==1) {
                std::cout<<"DIRECTORY_ONLINE"<<std::endl;
                if(control) break;
                sleep(80);
                return 0;
            }
            sleep(1);
        }
        if(!control || !online.iOnline)return 5;
    }
    if(registrationOnly){
        std::cout<<"CONTROL_READY"<<std::endl;
        if(!input(login.cUserName)||!input(login.cUserPwd)) return 2;
        sleep(2);
        session.id=NetClient_Logon_V4(SERVER_ACTIVE,&login,sizeof login);
    } else {
    ActiveDirectoryInfo d{};
    d.iSize=sizeof d;
    if(!input(d.cDsmIP)||!input(d.cAccontName)||!input(d.cAccontPwd))return 12;
    d.iDsmPort=6400;
    if(NetClient_SetDsmConfig(DSM_CMD_SET_DIRECTORY_INFO,&d,sizeof d)!=0) return 13;
    sleep(2);
    int count=0,query=-1;
    for(int i=0;i<2 && count==0;i++){
        query=NetClient_GetDsmRegstierInfo(DSM_CMD_GET_DEVCOUNT_WITHREG,&count,sizeof count);
        if(!count) sleep(1);
    }
    std::cout<<"DIRECTORY_COUNT "<<query<<" "<<count<<std::endl;
    if(count>0){
        DsmNvsRegInfoEx dev{};
        std::strcpy(dev.cFactoryID,login.cProductID);
        int result=NetClient_GetDsmRegstierInfo(DSM_CMD_GET_REGNVSBYID_WITHREG,&dev,sizeof dev);
        std::cout<<"DIRECTORY_LOOKUP "<<result<<std::endl;
        if(!result){
            AssignProxy ap{};
            std::strcpy(ap.cFactoryID,login.cProductID);
            int r=NetClient_GetDsmRegstierInfo(DSM_CMD_GET_ASSIGNPROXY_WITHREG,&ap,sizeof ap);
            if(!r && ap.cProxyIpV4[0] && ap.iProxyPort>0) {
                bool own=std::strncmp(ap.cProxyIpV4,wan.cWanIP,sizeof ap.cProxyIpV4)==0;
                std::cout<<"ASSIGNMENT "<<(own?1:0)<<" "<<ap.iProxyPort<<std::endl;
            }
            std::cout<<"PROXY_RESULT "<<r<<" "<<(r==0 && ap.cProxyIpV4[0] && ap.iProxyPort>0)<<std::endl;
        }
    }
    session.id=NetClient_Logon_V4(SERVER_REG_ACTIVE,&login,sizeof login);
    }
    if(session.id<0) {std::cerr<<"Login error "<<NetClient_GetLastError()<<"\n";return 6;}
    for(int i=0;i<30;++i){
        int status=NetClient_GetLogonStatus(session.id);
        if(i==0 || i==10 || i==20)std::cout<<"SDK_PHASE "<<i<<" "<<status<<std::endl;
        if(status==LOGON_SUCCESS) break;
        if((status!=LOGON_ING && status!=LOGON_DSMING && status!=LOGON_RETRY)||i==29) {
            std::cerr<<"Login status "<<status<<"\n"; return 7;
        }
        sleep(1);
    }
    std::cout<<"CALLBACK_AUTHENTICATED"<<std::endl;
    if(!registrationOnly){
        sleep(12);
        int status=NetClient_GetLogonStatus(session.id);
        std::cout<<"FINAL_STATUS "<<status<<std::endl;
        if(status!=LOGON_SUCCESS)return 18;
    }
    return 0;
}
