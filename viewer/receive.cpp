#include <arpa/inet.h>
#include <dlfcn.h>
#include <poll.h>
#include <pthread.h>
#include <unistd.h>

#include <atomic>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <map>
#include <mutex>
#include <string>
#include <vector>

#include "NetSdkClient.h"

namespace {

static FILE* output = nullptr;
volatile int startupMode = 1;
static std::atomic<bool> g_stopping{false};

// 12-byte framed output: [channel:u32be][type:u32be][len:u32be][payload]
static void emit(uint32_t ch, unsigned type, const unsigned char* data = nullptr, uint32_t n = 0) {
    uint32_t header[] = {htonl(ch), htonl(type), htonl(n)};
    flockfile(output);
    fwrite(header, 1, 12, output);
    if (n && data) fwrite(data, 1, n, output);
    fflush(output);
    funlockfile(output);
}

static void raw(unsigned, unsigned char* data, int n, RAWFRAME_INFO* info, void* user) {
    if (g_stopping.load()) return;
    if (!info || !data || n < 1 || n > 8388608 || info->nType > 2) return;
    unsigned enc = info->nEnCoder;
    if (enc != RAW_VIDEO_H264 && enc != RAW_VIDEO_H265 && enc != RAW_VIDEO_MJPEG) return;
    uint32_t ch = static_cast<uint32_t>(reinterpret_cast<uintptr_t>(user));
    if (ch == 0) ch = 1;
    emit(ch, enc, data, static_cast<uint32_t>(n));
}

template <size_t N>
bool readval(char (&s)[N]) {
    char line[N + 2] = {};
    if (!fgets(line, sizeof line, stdin)) return false;
    auto n = strcspn(line, "\r\n");
    if (!n || n >= N || line[n] != '\n') return false;
    std::memcpy(s, line, n);
    s[n] = 0;
    return true;
}

static bool read_line_poll(int fd, std::string& line, int timeout_ms) {
    static std::string pending;
    auto pos = pending.find('\n');
    if (pos != std::string::npos) {
        line = pending.substr(0, pos);
        if (!line.empty() && line.back() == '\r') line.pop_back();
        pending.erase(0, pos + 1);
        return true;
    }
    struct pollfd pfd{};
    pfd.fd = fd;
    pfd.events = POLLIN;
    int r = poll(&pfd, 1, timeout_ms);
    if (r <= 0) return false;
    char buf[4096];
    ssize_t n = read(fd, buf, sizeof(buf));
    if (n <= 0) {
        line = "__EOF__";
        return true;
    }
    pending.append(buf, static_cast<size_t>(n));
    pos = pending.find('\n');
    if (pos != std::string::npos) {
        line = pending.substr(0, pos);
        if (!line.empty() && line.back() == '\r') line.pop_back();
        pending.erase(0, pos + 1);
        return true;
    }
    return false;
}

static void notify(int, long, void*, void*) {}

}  // namespace

#define API(fn) auto fn = reinterpret_cast<decltype(&::fn)>(dlsym(h, #fn)); if (!fn) return 21

int main(int argc, char** argv) {
    if (startupMode != 1) return 20;
    output = fdopen(dup(1), "wb");
    if (!output) return 20;
    freopen("/dev/null", "w", stdout);
    freopen("/dev/null", "w", stderr);
#ifdef __APPLE__
    void* h = dlopen("./libnvssdk.dylib", RTLD_NOW | RTLD_LOCAL);
#else
    void* h = dlopen("./libnvssdk.so", RTLD_NOW | RTLD_LOCAL);
#endif
    if (!h) return 20;

    API(NetClient_Startup_V4);
    API(NetClient_SetNotifyFunction_V4);
    API(NetClient_Logon);
    API(NetClient_GetLogonStatus);
    API(NetClient_Logoff);
    API(NetClient_StartRecv_V5);
    API(NetClient_StartCaptureData);
    API(NetClient_StopRecv);
    API(NetClient_Cleanup);
    auto NetClient_GetChannelNum = reinterpret_cast<decltype(&::NetClient_GetChannelNum)>(dlsym(h, "NetClient_GetChannelNum"));

    if (NetClient_Startup_V4(0, 0, 0) != 0) return 22;
    if (argc == 2 && !std::strcmp(argv[1], "--check")) {
        NetClient_Cleanup();
        return 0;
    }
    if (NetClient_SetNotifyFunction_V4(notify, nullptr, nullptr, nullptr, nullptr)) return 24;

    LogonActiveServer login{};
    login.iSize = sizeof login;
    int id = -1;

#ifdef __APPLE__
    if (argc < 2 || argc > 3) return 23;
    const char* host = argv[1];
    int port = (argc == 3) ? std::atoi(argv[2]) : 3000;
    if (!host[0] || port < 1 || port > 65535) return 23;
    if (!readval(login.cUserName) || !readval(login.cUserPwd)) return 25;
    char empty[32] = {};
    id = NetClient_Logon(empty, const_cast<char*>(host), login.cUserName, login.cUserPwd, empty, port);
#else
    if (argc != 2) return 23;
    API(NetClient_SetPort);
    API(NetClient_SetDsmConfig);
    API(NetClient_Logon_V4);
    API(NetClient_GetDsmRegstierInfo);
    ActiveNetWanInfo wan{};
    wan.iSize = sizeof wan;
    wan.iWanPort = 6401;
    in_addr addr{};
    if (inet_pton(AF_INET, argv[1], &addr) != 1) return 23;
    std::strcpy(wan.cWanIP, argv[1]);
    if (!readval(login.cProductID) || !readval(login.cUserName) || !readval(login.cUserPwd)) return 25;
    ActiveDirectoryInfo d{};
    d.iSize = sizeof d;
    d.iDsmPort = 6400;
    if (!readval(d.cDsmIP) || !readval(d.cAccontName) || !readval(d.cAccontPwd)) return 25;
    if (NetClient_SetPort(6401, 0) ||
        NetClient_SetDsmConfig(DSM_CMD_SET_NET_WAN_INFO, &wan, sizeof wan) ||
        NetClient_SetDsmConfig(DSM_CMD_SET_DIRECTORY_INFO, &d, sizeof d)) {
        return 26;
    }
    sleep(2);
    int count = 0;
    for (int i = 0; i < 3 && !count; i++) {
        NetClient_GetDsmRegstierInfo(DSM_CMD_GET_DEVCOUNT_WITHREG, &count, sizeof count);
        if (!count) sleep(1);
    }
    DsmNvsRegInfoEx dev{};
    AssignProxy ap{};
    std::strcpy(dev.cFactoryID, login.cProductID);
    std::strcpy(ap.cFactoryID, login.cProductID);
    if (!count ||
        NetClient_GetDsmRegstierInfo(DSM_CMD_GET_REGNVSBYID_WITHREG, &dev, sizeof dev) ||
        NetClient_GetDsmRegstierInfo(DSM_CMD_GET_ASSIGNPROXY_WITHREG, &ap, sizeof ap) ||
        std::strncmp(ap.cProxyIpV4, wan.cWanIP, sizeof ap.cProxyIpV4)) {
        return 27;
    }
    emit(0, 101);
    id = NetClient_Logon_V4(SERVER_REG_ACTIVE, &login, sizeof login);
#endif

    if (id < 0) return 28;
    for (int i = 0; i < 30; i++) {
        int status = NetClient_GetLogonStatus(id);
        if (status == LOGON_SUCCESS) break;
        if (i == 29 || (status != LOGON_ING && status != LOGON_DSMING && status != LOGON_RETRY)) return 29;
        sleep(1);
    }

    if (NetClient_GetChannelNum) {
        int ch_num = 0;
        if (NetClient_GetChannelNum(id, &ch_num) == 0 && ch_num > 0 && ch_num <= 256) {
            uint32_t net_ch = htonl(static_cast<uint32_t>(ch_num));
            emit(0, 107, reinterpret_cast<const unsigned char*>(&net_ch), 4);
        }
    }
    emit(0, 102);

    std::map<uint32_t, unsigned> streams;
    int exit_code = 0;

    while (true) {
        if (NetClient_GetLogonStatus(id) != LOGON_SUCCESS) {
            exit_code = 29;
            break;
        }
        std::string line;
        if (read_line_poll(STDIN_FILENO, line, 200)) {
            if (line == "__EOF__" || line == "QUIT") {
                exit_code = 0;
                break;
            }
            if (line == "DIRECT" || line.rfind("OPEN ", 0) == 0) {
                int ch = 1, st = 1;
                if (line != "DIRECT") {
                    if (std::sscanf(line.c_str() + 5, "%d %d", &ch, &st) != 2 || ch < 1 || ch > 256 || st < 0 || st > 2) {
                        continue;
                    }
                }
                uint32_t key = (static_cast<uint32_t>(ch) << 16) | static_cast<uint32_t>(st);
                if (streams.count(key)) continue;
                NetClientPara p{};
                p.iSize = sizeof p;
                p.tCltInfo.m_iServerID = id;
                p.tCltInfo.m_iChannelNo = ch - 1;
                p.tCltInfo.m_iStreamNO = st;
                p.tCltInfo.m_iNetMode = NETMODE_TCP;
                p.tCltInfo.m_iTimeout = 10;
                p.pCbkRawFrm = raw;
                p.pvCbkRawFrmUsrData = reinterpret_cast<void*>(static_cast<uintptr_t>(ch));
                p.iIsForbidDecode = 1;
                p.iVideoRenderFlag = 1;
                unsigned sid = 0;
                int result = NetClient_StartRecv_V5(&sid, &p, sizeof p);
                if ((result == 0 || result == 1) && NetClient_StartCaptureData(sid) >= 0) {
                    streams[key] = sid;
                }
            } else if (line.rfind("CLOSE ", 0) == 0) {
                int ch = 0, st = 0;
                if (std::sscanf(line.c_str() + 6, "%d %d", &ch, &st) != 2) continue;
                uint32_t key = (static_cast<uint32_t>(ch) << 16) | static_cast<uint32_t>(st);
                auto it = streams.find(key);
                if (it != streams.end()) {
                    NetClient_StopRecv(it->second);
                    streams.erase(it);
                }
            }
        }
    }

    g_stopping.store(true);
    for (auto& kv : streams) NetClient_StopRecv(kv.second);
    NetClient_Logoff(id);
    NetClient_Cleanup();
    return exit_code;
}
