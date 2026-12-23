/* Compare complete block bytes and source consumption across buffer layouts. */
#define LZ4_HC_STATIC_LINKING_ONLY
#include "lz4hc.h"
#include <stdio.h>
#include <stdint.h>
#include <string.h>

enum layout { contiguous, relocated, external_dict, prefix_dict };

static void check_stream(int level, enum layout layout, int fill, int size, int pattern)
{
    char input[3072], other[1024], output[2048];
    for (int i = 0; i < 3 * size; ++i) {
        input[i] = pattern == 0 ? 'a' : pattern == 1 ? "abcdefghijklmnop"[i % 16]
                                                     : 'A' + (i * 5 + i % 13) % 11;
        if (i < size) other[i] = input[i];
    }
    LZ4_stream_t *fast = level ? NULL : LZ4_createStream();
    LZ4_streamHC_t *hc = level ? LZ4_createStreamHC() : NULL;
    if (level) LZ4_resetStreamHC(hc, level);
    int first = 0;
    if (layout == external_dict || layout == prefix_dict) {
        const char *dict = layout == external_dict ? other : input;
        if (level) LZ4_loadDictHC(hc, dict, size);
        else LZ4_loadDict(fast, dict, size);
        first = 1;
    }
    for (int block = first; block < 3; ++block) {
        const char *src = layout == relocated && block == 0 ? other : input + block * size;
        int consumed = size;
        int n;
        if (!level) n = LZ4_compress_fast_continue(fast, src, output, size, sizeof(output), 1);
        else if (fill) n = LZ4_compress_HC_continue_destSize(hc, src, output, &consumed, size / 2);
        else n = LZ4_compress_HC_continue(hc, src, output, size, sizeof(output));
        printf("%d %d %d %d %d %d %d %d ", level, layout, fill, size, pattern, block, n, consumed);
        for (int i = 0; i < n; ++i) printf("%02x", (unsigned char)output[i]);
        puts("");
        if (n <= 0 || consumed < size) break;
    }
    if (level) LZ4_freeStreamHC(hc);
    else LZ4_freeStream(fast);
}

/* Exercise both the separate dictionary lookup and the large-block table copy. */
static void check_attached(void)
{
    char dict[32768], src[16384], out[32768];
    const int levels[] = {2, 3, 9, 12};
    uint32_t x = 1981;
    for (size_t i = 0; i < sizeof(dict); ++i) {
        x = x * 1664525u + 1013904223u;
        dict[i] = 'a' + (x >> 28);
    }
    for (size_t i = 0; i < sizeof(src); i += 16) {
        x = x * 1664525u + 1013904223u;
        memcpy(src + i, dict + (x % (sizeof(dict) - 16)), 16);
    }
    LZ4_streamHC_t *dc = LZ4_createStreamHC(), *s = LZ4_createStreamHC();
    for (int dl = 2; dl <= 9; dl += 7) {
        LZ4_resetStreamHC(dc, dl);
        LZ4_loadDictHC(dc, dict, sizeof(dict));
        for (size_t l = 0; l < sizeof(levels)/sizeof(levels[0]); ++l) {
            for (int size = 64; size <= 8192; size *= 2) {
                LZ4_resetStreamHC(s, levels[l]);
                LZ4_attach_HC_dictionary(s, dc);
                for (int j = 0; j < 2; ++j) {
                    int n = LZ4_compress_HC_continue(s, src + j * size, out, size, sizeof(out));
                    printf("attached %d %d %d %d %d ", dl, levels[l], size, j, n);
                    for (int k = 0; k < n; ++k) printf("%02x", (unsigned char)out[k]);
                    puts("");
                }
            }
        }
    }
    LZ4_freeStreamHC(s);
    LZ4_freeStreamHC(dc);
}

int main(void)
{
    const int levels[] = {0, 2, 3, 9, 10, 12};
    for (size_t l = 0; l < sizeof(levels)/sizeof(levels[0]); ++l)
        for (int layout = contiguous; layout <= prefix_dict; ++layout)
            for (int fill = 0; fill <= (levels[l] != 0); ++fill)
                for (int size = 13; size <= 1024; size *= 2)
                    for (int pattern = 0; pattern < 3; ++pattern)
                        check_stream(levels[l], layout, fill, size, pattern);
    check_attached();
    return 0;
}
