#include <arpa/inet.h>
#include <dlfcn.h>
#include <poll.h>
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

#include "AVPlaySdkTypes.h"
#include "GlobalTypes.h"

namespace {

// P2PClientCmdCallBack enum values verified from libP2PSDK_V3.dylib (0xd9f68 / jump table 0x117660)
constexpr int P2P_CLI_CMD_CONNECTED = 1;
constexpr int P2P_CLI_CMD_ERROR = 2;
constexpr int P2P_CLI_STREAM_RELAY_2_HOLE = 3;
constexpr int P2P_CLI_STREAM_RELAY = 4;
constexpr int P2P_CLI_STREAM_HOLE = 5;

constexpr unsigned PKT_CONNECTED = 102;
constexpr unsigned PKT_SEND_MSG = 103;
constexpr unsigned PKT_STREAM_HOLE = 104;
constexpr unsigned PKT_STREAM_RELAY = 105;
constexpr unsigned PKT_CMD_ERROR = 106;

using fn_p2p_cli_init = int (*)(const char* local_id);
using fn_p2p_cli_cleanup = void (*)();
using fn_p2p_cli_set_natserver = int (*)(void* addr_list);
using fn_p2p_address_list_new = void* (*)();
using fn_p2p_address_free_list = void (*)(void* addr_list);
using fn_p2p_address_from_string = int (*)(void* addr, const char* ip);
using fn_p2p_address_set_port = int (*)(void* addr, uint16_t port);
using fn_p2p_append_address = int (*)(void* addr_list, const void* addr);

using fn_sendmsg_cb = int (*)(void* client, const char* data, size_t len, void* user);
using fn_cmd_cb = int (*)(void* client, int cmd, void* user, void* data, size_t len);
using fn_frame_cb = int (*)(short ch, short stream, void* data, size_t len, void* user);
using fn_info_cb = int (*)(short ch, short stream, void* data, size_t len, void* user);

using fn_p2p_cli_create = void* (*)(const char* remote_id, fn_sendmsg_cb sendmsg, fn_cmd_cb cmd, char mode, void* user);
using fn_p2p_cli_connect = int (*)(void* client, const char* session_id, const char* token);
using fn_p2p_cli_incoming_msg = int (*)(void* client, const char* data, size_t len);
using fn_p2p_cli_open_stream = int (*)(void* client, uint16_t ch, uint32_t stream_no, const char* proxy_url, fn_frame_cb on_frame, fn_info_cb on_info, void* user);
using fn_p2p_cli_close_stream = int (*)(void* client, uint16_t ch, uint32_t stream_no);
using fn_p2p_cli_free = void (*)(void* client);

using fn_TC_CreatePlayerFromStreamEx = int (*)(void* hwnd, unsigned char* header, int header_len, int stream_buf_size);
using fn_TC_PlayerControl = int (*)(int id, int cmd, void* param, int len, void* out);
using fn_TC_PutStreamToPlayer = int (*)(int id, unsigned char* buf, int len);
using fn_TC_DeletePlayer = int (*)(int id);
using fn_TC_SetVideoDecryptKey = int (*)(int id, char* key, int key_len);

struct ChannelState {
    uint16_t ch = 1;
    uint16_t stream = 1;
    bool via_relay = false;
    int player_id = -1;
    unsigned sdv_codec = RAW_VIDEO_H264;
};

static FILE* output = nullptr;
static std::atomic<bool> g_allow_relay{false};
static std::atomic<bool> g_connected{false};
static std::atomic<bool> g_relay_seen{false};
static std::atomic<bool> g_cmd_error{false};
static std::atomic<bool> g_stopping{false};

static fn_TC_CreatePlayerFromStreamEx g_tc_create = nullptr;
static fn_TC_PlayerControl g_tc_ctrl = nullptr;
static fn_TC_PutStreamToPlayer g_tc_put = nullptr;
static fn_TC_DeletePlayer g_tc_delete = nullptr;
static fn_TC_SetVideoDecryptKey g_tc_decrypt = nullptr;

static std::mutex g_chan_mtx;
static std::map<uint32_t, ChannelState> g_channels;
static std::string g_decrypt_key;

static uint32_t make_key(uint16_t ch, uint16_t stream) {
    return (static_cast<uint32_t>(ch) << 16) | static_cast<uint32_t>(stream);
}

// 12-byte framed output: [channel:u32be][type:u32be][len:u32be][payload]
static void emit(uint32_t ch, unsigned type, const unsigned char* data = nullptr, uint32_t n = 0) {
    uint32_t header[] = {htonl(ch), htonl(type), htonl(n)};
    flockfile(output);
    fwrite(header, 1, 12, output);
    if (n && data) fwrite(data, 1, n, output);
    fflush(output);
    funlockfile(output);
}

static unsigned detect_codec_from_annexb(const unsigned char* data, size_t len, unsigned fallback) {
    if (!data || len < 4) return fallback;
    if (data[0] == 0xff && data[1] == 0xd8 && data[2] == 0xff) return RAW_VIDEO_MJPEG;
    size_t limit = len < 4096 ? len : 4096;
    for (size_t i = 0; i + 4 < limit; ) {
        if (data[i] == 0 && data[i + 1] == 0) {
            size_t pos = 0;
            if (data[i + 2] == 1) {
                pos = i + 3;
            } else if (data[i + 2] == 0 && data[i + 3] == 1) {
                pos = i + 4;
            } else {
                ++i;
                continue;
            }
            if (pos + 1 < len) {
                unsigned char b0 = data[pos];
                unsigned char b1 = data[pos + 1];
                // HEVC VPS(32), SPS(33), PPS(34): forbidden_zero=0, nuh_layer_id_hi=0, tid>=1
                unsigned hevc_nal = (b0 >> 1) & 0x3f;
                if ((b0 & 0x81) == 0 && (b1 & 0x07) >= 1 && (hevc_nal == 32 || hevc_nal == 33 || hevc_nal == 34)) {
                    return RAW_VIDEO_H265;
                }
                // H.264 SPS(7), PPS(8): forbidden_zero=0
                unsigned avc_nal = b0 & 0x1f;
                if ((b0 & 0x80) == 0 && (avc_nal == 7 || avc_nal == 8)) {
                    return RAW_VIDEO_H264;
                }
            }
            i = pos;
        } else {
            ++i;
        }
    }
    return fallback;
}

static void on_raw_frame(unsigned, unsigned char* data, int n, RAWFRAME_INFO* info, void* user) {
    if (g_stopping.load()) return;
    if (!g_allow_relay.load() && (g_relay_seen.load() || g_cmd_error.load())) return;
    if (!info || !data || n < 1 || n > 8388608 || info->nType > 2) return;
    unsigned enc = info->nEnCoder;
    if (enc != RAW_VIDEO_H264 && enc != RAW_VIDEO_H265 && enc != RAW_VIDEO_MJPEG) return;
    enc = detect_codec_from_annexb(data, static_cast<size_t>(n), enc);
    uint32_t key = static_cast<uint32_t>(reinterpret_cast<uintptr_t>(user));
    uint16_t ch = static_cast<uint16_t>(key >> 16);
    if (ch == 0) ch = 1;
    emit(ch, enc, data, static_cast<uint32_t>(n));
}

static unsigned codec_from_sdv_mode(uint16_t mode) {
    if (mode == 23) return RAW_VIDEO_H265;
    if (mode == 41) return RAW_VIDEO_MJPEG;
    return RAW_VIDEO_H264;
}

static void parse_sdv_direct(ChannelState& st, const unsigned char* bytes, size_t len) {
    if ((len == 53 || len == 88) && bytes[8] == 0xff) {
        uint16_t mode = static_cast<uint16_t>(bytes[6] | (bytes[7] << 8));
        st.sdv_codec = codec_from_sdv_mode(mode);
        return;
    }
    if (len <= 32) return;
    uint32_t frame_id = 0, vlen = 0;
    std::memcpy(&frame_id, bytes + 0, 4);
    std::memcpy(&vlen, bytes + 0x14, 4);
    if (frame_id != 0x02000000u) return;
    uint8_t frame_type = bytes[8];
    if (frame_type > 2) return;
    uint16_t flags = static_cast<uint16_t>(bytes[0x1e] | (bytes[0x1f] << 8));
    size_t offset = 32;
    if ((flags & 0x0c) == 0x08 && len > 36) {
        uint32_t ext_len = 0;
        std::memcpy(&ext_len, bytes + 32, 4);
        if (ext_len <= len - 32) offset += ext_len;
    }
    if (vlen < 1 || vlen > 8388608 || offset + vlen > len) return;
    st.sdv_codec = detect_codec_from_annexb(bytes + offset, vlen, st.sdv_codec);
    emit(st.ch, st.sdv_codec, bytes + offset, vlen);
}

static int on_send_msg(void*, const char* data, size_t len, void*) {
    if (!data || !len || len > 1048576) return -1;
    emit(0, PKT_SEND_MSG, reinterpret_cast<const unsigned char*>(data), static_cast<uint32_t>(len));
    return 0;
}

static int on_cmd(void*, int cmd, void*, void*, size_t) {
    if (cmd == P2P_CLI_CMD_CONNECTED) {
        g_connected.store(true);
        emit(0, PKT_CONNECTED);
    } else if (cmd == P2P_CLI_STREAM_HOLE) {
        emit(0, PKT_STREAM_HOLE);
    } else if (cmd == P2P_CLI_STREAM_RELAY) {
        g_relay_seen.store(true);
        emit(0, PKT_STREAM_RELAY);
    } else if (cmd == P2P_CLI_CMD_ERROR) {
        g_cmd_error.store(true);
        emit(0, PKT_CMD_ERROR);
    }
    return 0;
}

static int on_info(short, short, void*, size_t, void*) {
    return 0;
}

static int on_frame(short ch_arg, short stream_arg, void* data, size_t len, void* user) {
    if (g_stopping.load()) return -1;
    if (!g_allow_relay.load() && (g_relay_seen.load() || g_cmd_error.load())) return -1;
    if (!data || !len || len > 8388608) return 0;

    uint32_t key = static_cast<uint32_t>(reinterpret_cast<uintptr_t>(user));
    if (key == 0) {
        uint16_t ch = ch_arg > 0 ? static_cast<uint16_t>(ch_arg) : 1;
        uint16_t st = stream_arg >= 0 ? static_cast<uint16_t>(stream_arg) : 1;
        key = make_key(ch, st);
    }

    auto* bytes = static_cast<unsigned char*>(data);
    std::lock_guard<std::mutex> lock(g_chan_mtx);
    auto it = g_channels.find(key);
    if (it == g_channels.end()) return 0;
    ChannelState& st = it->second;

    if (st.player_id < 0 && g_tc_create && g_tc_ctrl && g_tc_put && (len == 53 || len == 88)) {
        unsigned char hdr[PLAY_VIDEO_HEADER_LEN] = {};
        std::memcpy(hdr, bytes, len <= PLAY_VIDEO_HEADER_LEN ? len : PLAY_VIDEO_HEADER_LEN);
        int pid = g_tc_create(nullptr, hdr, PLAY_VIDEO_HEADER_LEN, 0);
        if (pid >= 0) {
            if (!g_decrypt_key.empty() && g_tc_decrypt) {
                g_tc_decrypt(pid, const_cast<char*>(g_decrypt_key.c_str()), static_cast<int>(g_decrypt_key.size()));
            }
            RawFrameNotifyInfo rfn{};
            rfn.pcbkRawFrameNotify = on_raw_frame;
            rfn.pUserData = reinterpret_cast<void*>(static_cast<uintptr_t>(key));
            rfn.iForbidDecodeEnable = RAW_NOTIFY_FORBID_DECODE;
            if (g_tc_ctrl(pid, CTRL_REGIST_RAW_FRAME_NOTIFY, &rfn, sizeof(rfn), nullptr) == 0) {
                st.player_id = pid;
                return 0;
            }
            if (g_tc_delete) g_tc_delete(pid);
        }
    }
    if (st.player_id >= 0 && g_tc_put) {
        g_tc_put(st.player_id, bytes, static_cast<int>(len));
        return 0;
    }

    parse_sdv_direct(st, bytes, len);
    return 0;
}

static bool decode_hex(const std::string& hex, std::string& out) {
    if (hex.size() % 2 != 0) return false;
    out.clear();
    out.reserve(hex.size() / 2);
    auto nib = [](char c) -> int {
        if (c >= '0' && c <= '9') return c - '0';
        if (c >= 'a' && c <= 'f') return c - 'a' + 10;
        if (c >= 'A' && c <= 'F') return c - 'A' + 10;
        return -1;
    };
    for (size_t i = 0; i < hex.size(); i += 2) {
        int hi = nib(hex[i]), lo = nib(hex[i + 1]);
        if (hi < 0 || lo < 0) return false;
        out.push_back(static_cast<char>((hi << 4) | lo));
    }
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

}  // namespace

#define P2P_SYM(fn) auto fn = reinterpret_cast<fn_##fn>(dlsym(p2p, #fn)); if (!fn) return 21

int main(int argc, char** argv) {
    output = fdopen(dup(1), "wb");
    if (!output) return 20;
    freopen("/dev/null", "w", stdout);
    freopen("/dev/null", "w", stderr);

    void* p2p = dlopen("./p2plib/libp2pv3client.dylib", RTLD_NOW | RTLD_LOCAL);
    if (!p2p) return 20;

    P2P_SYM(p2p_cli_init);
    P2P_SYM(p2p_cli_cleanup);
    P2P_SYM(p2p_cli_set_natserver);
    P2P_SYM(p2p_address_list_new);
    P2P_SYM(p2p_address_free_list);
    P2P_SYM(p2p_address_from_string);
    P2P_SYM(p2p_address_set_port);
    P2P_SYM(p2p_append_address);
    P2P_SYM(p2p_cli_create);
    P2P_SYM(p2p_cli_connect);
    P2P_SYM(p2p_cli_incoming_msg);
    P2P_SYM(p2p_cli_open_stream);
    P2P_SYM(p2p_cli_close_stream);
    P2P_SYM(p2p_cli_free);

    void* play = dlopen("./libplaysdk.dylib", RTLD_NOW | RTLD_LOCAL);
    if (play) {
        g_tc_create = reinterpret_cast<fn_TC_CreatePlayerFromStreamEx>(dlsym(play, "TC_CreatePlayerFromStreamEx"));
        g_tc_ctrl = reinterpret_cast<fn_TC_PlayerControl>(dlsym(play, "TC_PlayerControl"));
        g_tc_put = reinterpret_cast<fn_TC_PutStreamToPlayer>(dlsym(play, "TC_PutStreamToPlayer"));
        g_tc_delete = reinterpret_cast<fn_TC_DeletePlayer>(dlsym(play, "TC_DeletePlayer"));
        g_tc_decrypt = reinterpret_cast<fn_TC_SetVideoDecryptKey>(dlsym(play, "TC_SetVideoDecryptKey"));
    }

    if (argc == 2 && std::strcmp(argv[1], "--check") == 0) {
        if (p2p_cli_init("channel-one-check") != 0) return 22;
        p2p_cli_cleanup();
        return 0;
    }

    if (argc < 3 || argc > 4) return 23;
    const char* client_id = argv[1];
    const char* device_sn = argv[2];
    if (!client_id[0] || !device_sn[0]) return 23;
    if (argc == 4 && std::strcmp(argv[3], "1") == 0) {
        g_allow_relay.store(true);
    }

    if (p2p_cli_init(client_id) != 0) return 22;

    // mode = 1 (STREAM_FROM_CONNECT): direct hole-punch peer mode
    void* direct_client = p2p_cli_create(device_sn, on_send_msg, on_cmd, 1, nullptr);
    if (!direct_client) {
        p2p_cli_cleanup();
        return 24;
    }
    void* relay_client = nullptr;

    void* nat_list = p2p_address_list_new();
    bool has_nat = false;
    int exit_code = 0;

    while (true) {
        if (!g_allow_relay.load() && g_relay_seen.load()) {
            exit_code = 35;
            break;
        }
        if (!g_allow_relay.load() && g_cmd_error.load()) {
            exit_code = 29;
            break;
        }
        std::string line;
        if (read_line_poll(STDIN_FILENO, line, 150)) {
            if (line == "__EOF__" || line == "QUIT") {
                exit_code = 0;
                break;
            }
            if (line.rfind("KEY ", 0) == 0) {
                std::lock_guard<std::mutex> lock(g_chan_mtx);
                g_decrypt_key = line.substr(4);
                if (g_tc_decrypt) {
                    for (auto& kv : g_channels) {
                        if (kv.second.player_id >= 0) {
                            g_tc_decrypt(kv.second.player_id, const_cast<char*>(g_decrypt_key.c_str()), static_cast<int>(g_decrypt_key.size()));
                        }
                    }
                }
            } else if (line.rfind("NAT ", 0) == 0) {
                auto sp = line.find(' ', 4);
                if (sp != std::string::npos && nat_list) {
                    std::string ip = line.substr(4, sp - 4);
                    int port = std::atoi(line.substr(sp + 1).c_str());
                    if (!ip.empty() && port > 0 && port <= 65535) {
                        alignas(16) unsigned char addr[64] = {};
                        if (p2p_address_from_string(addr, ip.c_str()) == 0) {
                            p2p_address_set_port(addr, static_cast<uint16_t>(port));
                            if (p2p_append_address(nat_list, addr) == 0) has_nat = true;
                        }
                    }
                }
            } else if (line.rfind("CONNECT ", 0) == 0) {
                auto sp = line.find(' ', 8);
                if (sp == std::string::npos) {
                    exit_code = 25;
                    break;
                }
                std::string sess = line.substr(8, sp - 8);
                std::string tok = line.substr(sp + 1);
                if (has_nat && nat_list) {
                    p2p_cli_set_natserver(nat_list);
                }
                if (p2p_cli_connect(direct_client, sess.c_str(), tok.c_str()) != 0) {
                    exit_code = 28;
                    break;
                }
            } else if (line.rfind("MSG ", 0) == 0) {
                std::string raw;
                if (decode_hex(line.substr(4), raw) && !raw.empty()) {
                    p2p_cli_incoming_msg(direct_client, raw.data(), raw.size());
                }
            } else if (line.rfind("OPEN ", 0) == 0 || line == "DIRECT") {
                uint16_t ch = 1, stream = 1;
                if (line != "DIRECT") {
                    int c = 0, s = 0;
                    if (std::sscanf(line.c_str() + 5, "%d %d", &c, &s) != 2 || c < 1 || c > 256 || s < 0 || s > 2) {
                        continue;
                    }
                    ch = static_cast<uint16_t>(c);
                    stream = static_cast<uint16_t>(s);
                }
                if (!g_connected.load() || (!g_allow_relay.load() && (g_relay_seen.load() || g_cmd_error.load()))) {
                    exit_code = 30;
                    break;
                }
                uint32_t key = make_key(ch, stream);
                {
                    std::lock_guard<std::mutex> lock(g_chan_mtx);
                    if (g_channels.count(key)) continue;
                    g_channels[key] = ChannelState{ch, stream, false, -1, RAW_VIDEO_H264};
                }
                if (p2p_cli_open_stream(direct_client, ch, stream, nullptr, on_frame, on_info, reinterpret_cast<void*>(static_cast<uintptr_t>(key))) != 0) {
                    std::lock_guard<std::mutex> lock(g_chan_mtx);
                    g_channels.erase(key);
                }
            } else if (line.rfind("RELAY ", 0) == 0) {
                if (!g_allow_relay.load()) {
                    exit_code = 35;
                    break;
                }
                auto sp1 = line.find(' ', 6);
                if (sp1 == std::string::npos) continue;
                auto sp2 = line.find(' ', sp1 + 1);
                if (sp2 == std::string::npos) continue;
                int c = std::atoi(line.substr(6, sp1 - 6).c_str());
                int s = std::atoi(line.substr(sp1 + 1, sp2 - sp1 - 1).c_str());
                std::string url = line.substr(sp2 + 1);
                if (c < 1 || c > 256 || s < 0 || s > 2 || url.empty()) continue;
                if (!relay_client) {
                    relay_client = p2p_cli_create(device_sn, on_send_msg, on_cmd, 0, nullptr);
                    if (!relay_client) {
                        exit_code = 24;
                        break;
                    }
                }
                uint16_t ch = static_cast<uint16_t>(c);
                uint16_t stream = static_cast<uint16_t>(s);
                uint32_t key = make_key(ch, stream);
                {
                    std::lock_guard<std::mutex> lock(g_chan_mtx);
                    if (g_channels.count(key)) continue;
                    g_channels[key] = ChannelState{ch, stream, true, -1, RAW_VIDEO_H264};
                }
                g_relay_seen.store(true);
                if (p2p_cli_open_stream(relay_client, ch, stream, url.c_str(), on_frame, on_info, reinterpret_cast<void*>(static_cast<uintptr_t>(key))) != 0) {
                    std::lock_guard<std::mutex> lock(g_chan_mtx);
                    g_channels.erase(key);
                }
            } else if (line.rfind("CLOSE ", 0) == 0) {
                int c = 0, s = 0;
                if (std::sscanf(line.c_str() + 6, "%d %d", &c, &s) != 2 || c < 1 || c > 256 || s < 0 || s > 2) {
                    continue;
                }
                uint16_t ch = static_cast<uint16_t>(c);
                uint16_t stream = static_cast<uint16_t>(s);
                uint32_t key = make_key(ch, stream);
                bool via_relay = false;
                int pid = -1;
                {
                    std::lock_guard<std::mutex> lock(g_chan_mtx);
                    auto it = g_channels.find(key);
                    if (it == g_channels.end()) continue;
                    via_relay = it->second.via_relay;
                    pid = it->second.player_id;
                    g_channels.erase(it);
                }
                void* cli = via_relay ? relay_client : direct_client;
                if (cli) p2p_cli_close_stream(cli, ch, stream);
                if (pid >= 0 && g_tc_delete) g_tc_delete(pid);
            }
            // Ignore legacy KEYFRAME commands. This SDK's force-key-frame
            // entry point is incompatible with the old three-argument call.
        }
    }

    g_stopping.store(true);
    std::vector<ChannelState> closing;
    {
        std::lock_guard<std::mutex> lock(g_chan_mtx);
        for (auto& kv : g_channels) closing.push_back(kv.second);
        g_channels.clear();
    }
    for (auto& st : closing) {
        void* cli = st.via_relay ? relay_client : direct_client;
        if (cli) p2p_cli_close_stream(cli, st.ch, st.stream);
        if (st.player_id >= 0 && g_tc_delete) g_tc_delete(st.player_id);
    }
    if (nat_list) p2p_address_free_list(nat_list);
    if (relay_client) p2p_cli_free(relay_client);
    p2p_cli_free(direct_client);
    p2p_cli_cleanup();
    return exit_code;
}
