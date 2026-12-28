/* Compare sequence boundaries and incremental frame output with liblz4 1.12. */
#define LZ4_STATIC_LINKING_ONLY
#define LZ4F_STATIC_LINKING_ONLY
#include "lz4.h"
#include "lz4frame.h"
#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

static char input[150000], packed[170000], output[150000];

static void blocks(void) {
    for (int dict = 0; dict <= 4096; dict += 4096) {
        LZ4_stream_t *stream = LZ4_createStream();
        assert(stream);
        if (dict) LZ4_loadDict(stream, input, dict);
        int size = LZ4_compress_fast_continue(stream, input + dict, packed,
                                              64000, sizeof(packed), 1);
        assert(size > 0);
        LZ4_freeStream(stream);
        for (int i = 0; i <= size; i += 7) {
            for (int j = 0; j < 3; j++) {
                int used = i, cap = j == 0 ? 64000 : j == 1 ? i * 2 : i % 53;
                int n = LZ4_decompress_incomplete(packed, output, &used, cap, input, dict);
                assert(n >= 0 && n <= cap && used >= 0 && used <= i);
                assert(!memcmp(input + dict, output, n));
                printf("block %d %d %d %d %d\n", dict, i, cap, used, n);
            }
        }
    }
}

static void frame(int independent, int checksum, size_t step) {
    LZ4F_preferences_t prefs = LZ4F_INIT_PREFERENCES;
    prefs.frameInfo.blockMode = (LZ4F_blockMode_t)independent;
    prefs.frameInfo.blockChecksumFlag = (LZ4F_blockChecksum_t)checksum;
    prefs.frameInfo.contentChecksumFlag = LZ4F_contentChecksumEnabled;
    prefs.frameInfo.contentSize = sizeof(input);
    size_t size = LZ4F_compressFrame(packed, sizeof(packed), input, sizeof(input), &prefs);
    assert(!LZ4F_isError(size));
    LZ4F_dctx *ctx = NULL;
    assert(!LZ4F_createDecompressionContext(&ctx, LZ4F_VERSION));
    LZ4F_setProgressiveDecoding(ctx, 1);
    size_t in = 0, out = 0, hint;
    do {
        size_t n = size - in, m = sizeof(output) - out;
        if (n > step) n = step;
        if (m > 8192) m = 8192;
        hint = LZ4F_decompress(ctx, output + out, &m, packed + in, &n, NULL);
        assert(!LZ4F_isError(hint) && (n || m || !hint));
        in += n;
        out += m;
        printf("frame %d %d %zu %zu %zu %zu\n", independent, checksum, step, in, out, hint);
    } while (hint);
    assert(in == size && out == sizeof(input) && !memcmp(input, output, out));
    LZ4F_freeDecompressionContext(ctx);
}

int main(void) {
    uint32_t state = 17;
    for (size_t i = 0; i < sizeof(input); i++) {
        state = state * 1664525u + 1013904223u;
        input[i] = i > 4096 && i % 521 > 61 ? input[i - 4096] : (char)(state >> 24);
    }
    blocks();
    for (int i = 0; i < 4; i++) {
        frame(i / 2, i % 2, 13);
        frame(i / 2, i % 2, 1024);
    }
}
