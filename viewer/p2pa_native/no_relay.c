// Network-free RTMP backend for Channel One's isolated Easy7 8.20 runtime.
// The player uses its own peer connection when RTMP_SetupURL returns false.
// Never inspect or retain URLs, packets or the private configuration.
#include <stdlib.h>

// liblvmedia writes fields through offset 0x424b before SetupURL. The build
// consuming this private ABI is pinned by digest in prepare_runtime().
void *RTMP_Alloc(void) {
    void *ctx = calloc(1, 0x5000);
    if (!ctx) abort();
    return ctx;
}
void RTMP_Free(void *ctx) { free(ctx); }
void RTMP_Init(void *ctx) {}
void RTMP_SetBufferMS(void *ctx, int milliseconds) {}
void RTMP_SetPrivateMode(void *ctx, ...) {}
void RTMP_InitPrivateConfig(void *ctx, ...) {}
int RTMP_SetupURL(void *ctx, const char *url) { return 0; }
int RTMP_Connect(void *ctx, void *packet) { return 0; }
int RTMP_ConnectStream(void *ctx, int seek) { return 0; }
int RTMP_IsConnected(void *ctx) { return 0; }
void RTMP_Close(void *ctx) {}

// Anything that requires an open RTMP stream is unreachable. Fail closed if
// the pinned media SDK ever tries to send, receive or process a relay packet.
#define UNAVAILABLE(name) void name(void) { abort(); }
UNAVAILABLE(RTMP_SetReadTimeout)
UNAVAILABLE(RTMP_ClientPacket)
UNAVAILABLE(RTMP_Pause)
UNAVAILABLE(RTMP_ReadPacket)
UNAVAILABLE(RTMP_SendPacket)
UNAVAILABLE(RTMP_SendPlay)
UNAVAILABLE(RTMP_SendSeek)
UNAVAILABLE(RTMPPacket_Free)
UNAVAILABLE(AMFProp_GetNumber)
UNAVAILABLE(AMFProp_GetObject)
UNAVAILABLE(AMFProp_GetString)
UNAVAILABLE(AMF_Decode)
UNAVAILABLE(AMF_EncodeNamedBoolean)
UNAVAILABLE(AMF_EncodeNamedNumber)
UNAVAILABLE(AMF_EncodeNamedString)
UNAVAILABLE(AMF_EncodeNumber)
UNAVAILABLE(AMF_EncodeString)
UNAVAILABLE(AMF_GetProp)
UNAVAILABLE(AMF_Reset)
