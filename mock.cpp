// Local test doubles only. Never link these into the VPS binary.
#include <cstdlib>
#include "NetSdkClient.h"
int NetClient_Startup_V4(int,int,int){return 0;}
int NetClient_Cleanup(){return 0;}
int NetClient_Logoff(int){return 0;}
int NetClient_SetDsmConfig(int,void*,int){return 0;}
int NetClient_GetDsmRegstierInfo(int,void* arg,int){
    static_cast<DsmOnline*>(arg)->iOnline=!std::getenv("OFFLINE");return 0;
}
int NetClient_Logon_V4(int type,void*,int){return type==SERVER_ACTIVE?1:-1;}
int NetClient_GetLogonStatus(int){return std::getenv("DENIED")?99:LOGON_SUCCESS;}
int NetClient_StartRecv_V5(unsigned*,NetClientPara* p,int){
    unsigned char buf[42]={};
    if(!std::getenv("EMPTY"))p->cbkDataArrive(0,buf,sizeof buf,nullptr);
    return 0;
}
int NetClient_StopRecv(unsigned){return 0;}
extern "C" unsigned mock_sleep(unsigned){return 0;}
int NetClient_SetPort(int port,int){return port==6400?0:-1;}
