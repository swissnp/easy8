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
int NetClient_GetLogonStatus(int){static int poll=0; if(!poll++)return LOGON_RETRY;return std::getenv("DENIED")?99:LOGON_SUCCESS;}
int NetClient_StartRecv_V5(unsigned*,NetClientPara* p,int){
    if(p->tCltInfo.m_iNetMode!=NETMODE_P2P||std::getenv("REJECT"))return -1;
    unsigned char buf[42]={};
    if(!std::getenv("EMPTY"))p->cbkDataArrive(0,buf,sizeof buf,nullptr);
    return 0;
}
int NetClient_StopRecv(unsigned){return 0;}
extern "C" unsigned mock_sleep(unsigned){return 0;}
int NetClient_SetPort(int port,int){return port==6400?0:-1;}

unsigned long NetClient_GetLastError(){return 1;}
int NetClient_GetRecvInfoById(int,void* p,int){static_cast<RecvInfo*>(p)->iNetMode=5;return 0;}
int NetClient_StartCaptureData(unsigned long){return 0;}
int NetClient_StartRecv_V4(unsigned*,CLIENTINFO*,NVSDATA_NOTIFY,void*){return -3;}
