#include <arpa/inet.h>
#include <atomic>
#include <cstdio>
#include <cstring>
#include <iostream>
#include <string>
#include <unistd.h>
#include "NetSdkClient.h"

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
    if(NetClient_Startup_V4(0,0,0)!=0) return 3;
    Session session;
    if(NetClient_SetPort(port,0)!=0) return 10;
    if(NetClient_SetDsmConfig(DSM_CMD_SET_NET_WAN_INFO,&wan,sizeof wan)!=0) return 4;
    DsmOnline online{};
    online.iSize=sizeof online;
    std::strcpy(online.cProductID,login.cProductID);
    for(int i=0;i<120;++i) {
        if(NetClient_GetDsmRegstierInfo(DSM_CMD_GET_ONLINE_STATE,&online,sizeof online)==0 &&
           online.iOnline==1) break;
        if(i==119) { std::cerr<<"Registration not confirmed\n"; return 5; }
        sleep(1);
    }
    std::cerr<<"Registration confirmed\n";
    if(registrationOnly) return 0;
    session.id=NetClient_Logon_V4(SERVER_ACTIVE,&login,sizeof login);
    if(session.id<0) {std::cerr<<"Login error "<<NetClient_GetLastError()<<"\n";return 6;}
    for(int i=0;i<30;++i){
        int status=NetClient_GetLogonStatus(session.id);
        if(status==LOGON_SUCCESS) break;
        if((status!=LOGON_ING && status!=LOGON_DSMING && status!=LOGON_RETRY)||i==29) {
            std::cerr<<"Login status "<<status<<"\n"; return 7;
        }
        sleep(1);
    }
    std::cerr<<"Login confirmed, requesting P2P mode 5\n";
    NetClientPara p{};
    p.iSize=sizeof p;
    p.tCltInfo.m_iServerID=session.id;
    p.tCltInfo.m_iChannelNo=0;
    p.tCltInfo.m_iStreamNO=1;
    p.tCltInfo.m_iNetMode=NETMODE_P2P;
    p.tCltInfo.m_iTimeout=20;
    p.cbkDataArrive=countData;
    unsigned stream=0;
    int rc=NetClient_StartRecv_V5(&stream,&p,sizeof p);
    if(rc==-3){
        std::cerr<<"Stream rejected V5 mode 5 error "<<NetClient_GetLastError()<<"\n";
        rc=NetClient_StartRecv_V4(&stream,&p.tCltInfo,countData,nullptr);
        if(rc==-3){
            std::cerr<<"Stream rejected V4 mode 5 error "<<NetClient_GetLastError()<<"\n";
            p.tCltInfo.m_iNetMode=NETMODE_TCP;
            std::cerr<<"Requested TCP control\n";
            rc=NetClient_StartRecv_V5(&stream,&p,sizeof p);
        }
    }
    if(rc!=0 && rc!=1){std::cerr<<"Stream rejected "<<rc<<" error "<<NetClient_GetLastError()<<"\n";return 8;}
    int capture=NetClient_StartCaptureData(stream);
    std::cerr<<"Capture result "<<capture<<"\n";
    for(int i=0;i<10 && received.load()<512*1024;++i) sleep(1);
    RecvInfo info{};
    info.iSize=sizeof info;
    if(NetClient_GetRecvInfoById(stream,&info,sizeof info)==0)
        std::cerr<<"Reported mode "<<info.iNetMode<<" channel "<<info.iChanNo<<" stream "<<info.iStreamNo<<"\n";
    else std::cerr<<"Mode unavailable\n";
    NetClient_StopRecv(stream);
    std::cout<<"Channel 1 substream bytes: "<<received.load()<<"\n";
    return received.load()?0:9;
}
