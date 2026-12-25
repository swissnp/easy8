#include <cstdio>
#include <dlfcn.h>
#include "NetSdkClient.h"
int main(){
 void *h=dlopen("./libnvssdk.dylib",RTLD_NOW|RTLD_LOCAL);
 if(!h){puts(dlerror());return 1;}
 auto start=(decltype(&NetClient_Startup_V4))dlsym(h,"NetClient_Startup_V4");
 auto end=(decltype(&NetClient_Cleanup))dlsym(h,"NetClient_Cleanup");
 printf("size %lu, startup %d\n",sizeof(NetClientPara),start(0,0,0));fflush(stdout);end();
}
