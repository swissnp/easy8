// Header-checked bridge. Only this translation unit depends on FFmpeg layouts.
#include <libavcodec/avcodec.h>
#include <libswscale/swscale.h>
#include <libavutil/mem.h>
#include <stdint.h>
#include <string.h>

#ifdef _WIN32
#define EXPORT __declspec(dllexport)
#else
#define EXPORT __attribute__((visibility("default")))
#endif

typedef struct {
    AVCodecContext *codec;
    AVCodecParserContext *parser;
    AVPacket *packet;
    AVFrame *frame;
    struct SwsContext *scale;
} Video;

EXPORT void video_free(Video *v) {
    if (!v) return;
    avcodec_free_context(&v->codec);
    if (v->parser) av_parser_close(v->parser);
    av_packet_free(&v->packet);
    av_frame_free(&v->frame);
    sws_freeContext(v->scale);
    av_free(v);
}

EXPORT Video *video_open(int hevc) {
    const AVCodec *codec = avcodec_find_decoder(hevc ? AV_CODEC_ID_HEVC : AV_CODEC_ID_H264);
    if (!codec) return NULL;
    Video *v = av_mallocz(sizeof(*v));
    if (!v) return NULL;
    v->codec = avcodec_alloc_context3(codec);
    v->packet = av_packet_alloc();
    v->frame = av_frame_alloc();
    if (!v->codec || !v->packet || !v->frame) goto failed;
    v->codec->thread_count = 1;
    v->codec->flags |= AV_CODEC_FLAG_LOW_DELAY;
    v->codec->max_pixels = 4096 * 4096;
    if (avcodec_open2(v->codec, codec, NULL) < 0) goto failed;
    return v;
failed:
    video_free(v);
    return NULL;
}

// Complete SDK access units bypass the parser, so no extra frame is needed
// to release the first picture. Byte streams use the padded parser path.
EXPORT int video_send(Video *v, const uint8_t *data, int len, int fragmented) {
    AVPacket *p = v->packet;
    av_packet_unref(p);
    if (len <= 0 || len > 16777216 || av_new_packet(p, len) < 0) return -1;
    memcpy(p->data, data, len);
    int used = len;
    if (fragmented) {
        if (!v->parser) v->parser = av_parser_init(v->codec->codec_id);
        if (!v->parser) return -1;
        uint8_t *out = NULL;
        int size = 0;
        used = av_parser_parse2(v->parser, v->codec, &out, &size, p->data, len,
                                AV_NOPTS_VALUE, AV_NOPTS_VALUE, 0);
        if (used < 0 || !size) return used > 0 ? used : -1;
        AVPacket *parsed = av_packet_alloc();
        if (!parsed || av_new_packet(parsed, size) < 0) {
            av_packet_free(&parsed);
            return -1;
        }
        memcpy(parsed->data, out, size);
        av_packet_unref(p);
        av_packet_move_ref(p, parsed);
        av_packet_free(&parsed);
    }
    // A corrupt packet is recoverable. The next keyframe may resynchronize.
    int rc = avcodec_send_packet(v->codec, p);
    return rc < 0 && rc != AVERROR_INVALIDDATA ? -1 : used;
}

EXPORT int video_receive(Video *v, int *width, int *height) {
    AVFrame *f = v->frame;
    int rc = avcodec_receive_frame(v->codec, f);
    if (rc == AVERROR(EAGAIN) || rc == AVERROR_EOF || rc == AVERROR_INVALIDDATA) return 0;
    if (rc < 0 || f->width < 1 || f->height < 1 || f->width > 8192 ||
        f->height > 8192 || f->width * f->height > 4096 * 4096) return -1;
    *width = f->width;
    *height = f->height;
    return 1;
}

EXPORT int video_rgba(Video *v, uint8_t *dst, size_t capacity) {
    AVFrame *f = v->frame;
    if (!dst || capacity < (size_t)f->width * f->height * 4 + AV_INPUT_BUFFER_PADDING_SIZE) return -1;
    v->scale = sws_getCachedContext(v->scale, f->width, f->height, f->format,
                                    f->width, f->height, AV_PIX_FMT_RGBA,
                                    SWS_BILINEAR, NULL, NULL, NULL);
    if (!v->scale) return -1;
    uint8_t *planes[4] = {dst, NULL, NULL, NULL};
    int lines[4] = {f->width * 4, 0, 0, 0};
    return sws_scale(v->scale, (const uint8_t *const *)f->data, f->linesize,
                     0, f->height, planes, lines) == f->height ? 0 : -1;
}
