/*
 * Run tools/check_frame_compression.sh to compare both implementations.
 * Each line contains a scenario and its output length and FNV-1a hash,
 * an error name, or a numeric bound.
 */
#include <limits.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define LZ4F_STATIC_LINKING_ONLY
#include "lz4frame.h"
#include "lz4frame_static.h"

static uint32_t lcg_state;
static uint32_t next_rand(void) {
    lcg_state = lcg_state * 1664525u + 1013904223u;
    return lcg_state;
}

static void gen_dict(unsigned char* d, size_t n, uint32_t seed) {
    lcg_state = seed;
    for (size_t i = 0; i < n; i++) d[i] = (unsigned char)('a' + (next_rand() >> 24) % 26);
}

static void gen_data(unsigned char* out, size_t n, const unsigned char* dict, size_t dn, uint32_t seed) {
    size_t i = 0;
    lcg_state = seed;
    while (i < n) {
        uint32_t r = next_rand();
        if (r % 4 == 0) {
            size_t len = (r >> 8) % 8;
            for (size_t k = 0; k < len && i < n; k++) out[i++] = (unsigned char)('a' + (next_rand() >> 24) % 26);
        } else {
            size_t len = 8 + (r >> 8) % 56;
            size_t off = (r >> 14) % (dn - len);
            for (size_t k = 0; k < len && i < n; k++) out[i++] = dict[off + k];
        }
    }
}

static uint64_t fnv(const unsigned char* p, size_t n) {
    uint64_t h = 0xcbf29ce484222325ull;
    for (size_t i = 0; i < n; i++) { h ^= p[i]; h *= 0x100000001b3ull; }
    return h;
}

static void report(const char* name, const unsigned char* out, size_t n) {
    if (LZ4F_isError(n)) printf("%s ERR %s\n", name, LZ4F_getErrorName(n));
    else printf("%s %zu %016llx\n", name, n, (unsigned long long)fnv(out, n));
}

static LZ4F_preferences_t mkprefs(int level, int bsid, int independent, int cks, int autoflush) {
    LZ4F_preferences_t p;
    memset(&p, 0, sizeof(p));
    p.compressionLevel = level;
    p.frameInfo.blockSizeID = (LZ4F_blockSizeID_t)bsid;
    p.frameInfo.blockMode = independent ? LZ4F_blockIndependent : LZ4F_blockLinked;
    p.frameInfo.contentChecksumFlag = (cks & 1) ? LZ4F_contentChecksumEnabled : LZ4F_noContentChecksum;
    p.frameInfo.blockChecksumFlag = (cks & 2) ? LZ4F_blockChecksumEnabled : LZ4F_noBlockChecksum;
    p.autoFlush = (unsigned)autoflush;
    return p;
}

#define DICT_LEN 32768
#define DATA_LEN 300000
#define JOB_DATA_LEN (2u * 1024 * 1024 + 39)
static unsigned char dict[DICT_LEN];
static unsigned char data[JOB_DATA_LEN];
static unsigned char* out;
static unsigned char* tmp;
#define OUT_CAP (8u << 20)

static const size_t chunk_pattern[] = { 1, 777, 65536, 3000, 100000, 13, 70000 };

/* mode: 0 plain, 1 usingDict, 2 usingCDict */
static size_t stream_run(const LZ4F_preferences_t* p, int mode, const LZ4F_CDict* cdict,
                         size_t n, int flush_every, int stable) {
    LZ4F_cctx* c;
    size_t pos = 0, r, off = 0;
    int k = 0;
    LZ4F_compressOptions_t opt;
    memset(&opt, 0, sizeof(opt));
    opt.stableSrc = (unsigned)stable;
    LZ4F_createCompressionContext(&c, LZ4F_VERSION);
    if (mode == 0) r = LZ4F_compressBegin(c, out, OUT_CAP, p);
    else if (mode == 1) r = LZ4F_compressBegin_usingDict(c, out, OUT_CAP, dict, DICT_LEN, p);
    else r = LZ4F_compressBegin_usingCDict(c, out, OUT_CAP, cdict, p);
    if (LZ4F_isError(r)) { LZ4F_freeCompressionContext(c); return r; }
    pos += r;
    while (off < n) {
        size_t len = chunk_pattern[k % 7];
        const unsigned char* src;
        if (len > n - off) len = n - off;
        if (stable) src = data + off;
        else { memcpy(tmp, data + off, len); src = tmp; }
        r = LZ4F_compressUpdate(c, out + pos, LZ4F_compressBound(len, p), src, len, &opt);
        if (!stable) memset(tmp, 0xA5, len);
        if (LZ4F_isError(r)) { LZ4F_freeCompressionContext(c); return r; }
        pos += r;
        off += len;
        k++;
        if (flush_every && (k % flush_every) == 0) {
            const size_t cap = p->nbWorkers ? 4093 : LZ4F_compressBound(0, p);
            do {
                r = LZ4F_flush(c, out + pos, cap, &opt);
                if (LZ4F_isError(r)) { LZ4F_freeCompressionContext(c); return r; }
                pos += r;
            } while (r == cap);
        }
    }
    const size_t cap = p->nbWorkers ? 4093 : LZ4F_compressBound(0, p);
    do {
        r = LZ4F_compressEnd(c, out + pos, cap, &opt);
        if (LZ4F_isError(r)) { LZ4F_freeCompressionContext(c); return r; }
        pos += r;
    } while (r == cap);
    LZ4F_freeCompressionContext(c);
    return pos;
}

/* ops: positive = compressUpdate(size), negative = uncompressedUpdate(size), 0 = flush */
static size_t mixed_run(const LZ4F_preferences_t* p, const int* ops, int nops) {
    LZ4F_cctx* c;
    size_t pos = 0, r, off = 0;
    LZ4F_createCompressionContext(&c, LZ4F_VERSION);
    r = LZ4F_compressBegin(c, out, OUT_CAP, p);
    if (LZ4F_isError(r)) { LZ4F_freeCompressionContext(c); return r; }
    pos += r;
    for (int i = 0; i < nops; i++) {
        int op = ops[i];
        if (op == 0) {
            r = LZ4F_flush(c, out + pos, OUT_CAP - pos, NULL);
        } else {
            size_t len = (size_t)(op > 0 ? op : -op);
            if (op > 0) r = LZ4F_compressUpdate(c, out + pos, OUT_CAP - pos, data + off, len, NULL);
            else r = LZ4F_uncompressedUpdate(c, out + pos, OUT_CAP - pos, data + off, len, NULL);
            off += len;
        }
        if (LZ4F_isError(r)) { LZ4F_freeCompressionContext(c); return r; }
        pos += r;
    }
    r = LZ4F_compressEnd(c, out + pos, OUT_CAP - pos, NULL);
    LZ4F_freeCompressionContext(c);
    if (LZ4F_isError(r)) return r;
    return pos + r;
}

int main(void) {
    char name[256];
    static const int levels[] = { -5, -1, 0, 1, 2, 3, 9, 10, 12 };
    static const size_t sizes[] = { 0, 1, 1000, 65536, 300000 };
    static const size_t bound_sizes[] = { 0, 1, 1000, 65535, 65536, 65537, 100000, 4194304, 5000000 };
    out = malloc(OUT_CAP);
    tmp = malloc(OUT_CAP);
    gen_dict(dict, DICT_LEN, 12345u);
    gen_data(data, JOB_DATA_LEN, dict, DICT_LEN, 777u);

    /* Worker completion order changes per-call lengths, so compare complete
       frames, including a flush split over many small destination buffers. */
    printf("worker_limit %u\n", LZ4F_getMaxNbWorkers());
    for (unsigned workers = 1; workers <= 4; workers *= 2) {
        for (int independent = 0; independent <= 1; ++independent) {
            const int job_levels[] = { 1, 2, 9, 12 };
            for (unsigned i = 0; i < 4; ++i) {
                LZ4F_preferences_t p = mkprefs(job_levels[i], 5, independent, 3, 0);
                p.nbWorkers = workers;
                size_t n = stream_run(&p, 1, NULL, JOB_DATA_LEN, 29, 0);
                snprintf(name, sizeof(name), "workers_%u_independent_%d_level_%d",
                         workers, independent, job_levels[i]);
                if (LZ4F_isError(n)) return 1;
                report(name, out, n);
                n = LZ4F_compressFrame(out, OUT_CAP, data, JOB_DATA_LEN, &p);
                if (LZ4F_isError(n)) return 1;
                report("one_shot_jobs", out, n);
            }
        }
    }

    /* compressFrame, NULL prefs */
    for (size_t s = 0; s < sizeof(sizes) / sizeof(sizes[0]); s++) {
        size_t n = LZ4F_compressFrame(out, OUT_CAP, data, sizes[s], NULL);
        sprintf(name, "frame_null_%zu", sizes[s]);
        report(name, out, n);
    }

    /* compressFrame, prefs matrix */
    for (size_t l = 0; l < sizeof(levels) / sizeof(levels[0]); l++)
    for (int bsid = 4; bsid <= 7; bsid += 3)
    for (int ind = 0; ind <= 1; ind++)
    for (int cks = 0; cks <= 3; cks += 3)
    for (size_t s = 2; s < sizeof(sizes) / sizeof(sizes[0]); s++) {
        LZ4F_preferences_t p = mkprefs(levels[l], bsid, ind, cks, 0);
        size_t n = LZ4F_compressFrame(out, OUT_CAP, data, sizes[s], &p);
        sprintf(name, "frame_l%d_b%d_i%d_c%d_%zu", levels[l], bsid, ind, cks, sizes[s]);
        report(name, out, n);
    }
    {   /* contentSize auto-correction + bsid 0 */
        LZ4F_preferences_t p = mkprefs(1, 0, 0, 1, 0);
        p.frameInfo.contentSize = 1;
        size_t n = LZ4F_compressFrame(out, OUT_CAP, data, 300000, &p);
        report("frame_contentsize_300000", out, n);
        p.favorDecSpeed = 1; p.compressionLevel = 11;
        n = LZ4F_compressFrame(out, OUT_CAP, data, 300000, &p);
        report("frame_favor_l11_300000", out, n);
    }

    /* streaming */
    {
        static const int slevels[] = { -3, 1, 9 };
        for (size_t l = 0; l < 3; l++)
        for (int bsid = 4; bsid <= 5; bsid++)
        for (int ind = 0; ind <= 1; ind++)
        for (int af = 0; af <= 1; af++)
        for (int fl = 0; fl <= 3; fl += 3)
        for (int st = 0; st <= 1; st++) {
            LZ4F_preferences_t p = mkprefs(slevels[l], bsid, ind, 3, af);
            size_t n = stream_run(&p, 0, NULL, DATA_LEN, fl, st);
            sprintf(name, "stream_l%d_b%d_i%d_af%d_fl%d_st%d", slevels[l], bsid, ind, af, fl, st);
            report(name, out, n);
        }
    }

    /* dictionaries */
    {
        static const int dlevels[] = { -2, 1, 2, 3, 9, 10, 11, 12 };
        LZ4F_CDict* cd = LZ4F_createCDict(dict, DICT_LEN);
        for (size_t l = 0; l < sizeof(dlevels) / sizeof(dlevels[0]); l++)
        for (int ind = 0; ind <= 1; ind++)
        for (int af = 0; af <= 1; af++) {
            LZ4F_preferences_t p = mkprefs(dlevels[l], 4, ind, 1, af);
            p.frameInfo.dictID = 0x1234;
            size_t n = stream_run(&p, 1, NULL, DATA_LEN, 0, 0);
            sprintf(name, "usingdict_l%d_i%d_af%d", dlevels[l], ind, af);
            report(name, out, n);
            n = stream_run(&p, 2, cd, DATA_LEN, 0, 0);
            sprintf(name, "usingcdict_stream_l%d_i%d_af%d", dlevels[l], ind, af);
            report(name, out, n);
            for (size_t s = 2; s < sizeof(sizes) / sizeof(sizes[0]); s++) {
                LZ4F_cctx* c;
                LZ4F_createCompressionContext(&c, LZ4F_VERSION);
                n = LZ4F_compressFrame_usingCDict(c, out, OUT_CAP, data, sizes[s], cd, &p);
                LZ4F_freeCompressionContext(c);
                sprintf(name, "cdictframe_l%d_i%d_af%d_%zu", dlevels[l], ind, af, sizes[s]);
                report(name, out, n);
            }
        }
        {   /* a small dict (<64KB window, tail-trimmed when >64KB) */
            static unsigned char bigdict[70000];
            for (size_t i = 0; i < sizeof(bigdict); i++) bigdict[i] = dict[i % DICT_LEN];
            LZ4F_CDict* cd2 = LZ4F_createCDict(bigdict, sizeof(bigdict));
            LZ4F_preferences_t p = mkprefs(1, 4, 1, 0, 0);
            LZ4F_cctx* c;
            LZ4F_createCompressionContext(&c, LZ4F_VERSION);
            size_t n = LZ4F_compressFrame_usingCDict(c, out, OUT_CAP, data, 300000, cd2, &p);
            report("cdictframe_bigdict_l1_300000", out, n);
            p.compressionLevel = 9;
            n = LZ4F_compressFrame_usingCDict(c, out, OUT_CAP, data, 300000, cd2, &p);
            report("cdictframe_bigdict_l9_300000", out, n);
            n = LZ4F_compressFrame_usingCDict(c, out, OUT_CAP, data, 300000, NULL, &p);
            report("cdictframe_nulldict_l9_300000", out, n);
            LZ4F_freeCompressionContext(c);
            LZ4F_freeCDict(cd2);
        }
        LZ4F_freeCDict(cd);
    }

    /* mixed compressed / uncompressed updates (independent blocks only) */
    {
        static const int ops1[] = { 5000, -3000, 70000, -100000, 10, 0, -5, 20000 };
        static const int ops2[] = { 12, -11 };
        static const int ops3[] = { -70000, 70000, -1, 0, 1 };
        static const int mlevels[] = { 1, 9 };
        for (int l = 0; l < 2; l++)
        for (int af = 0; af <= 1; af++)
        for (int cks = 0; cks <= 3; cks += 3) {
            LZ4F_preferences_t p = mkprefs(mlevels[l], 4, 1, cks, af);
            size_t n = mixed_run(&p, ops1, 8);
            sprintf(name, "mixed1_l%d_af%d_c%d", mlevels[l], af, cks);
            report(name, out, n);
            n = mixed_run(&p, ops2, 2);
            sprintf(name, "mixed2_l%d_af%d_c%d", mlevels[l], af, cks);
            report(name, out, n);
            n = mixed_run(&p, ops3, 5);
            sprintf(name, "mixed3_l%d_af%d_c%d", mlevels[l], af, cks);
            report(name, out, n);
        }
    }

    /* bounds */
    for (size_t s = 0; s < sizeof(bound_sizes) / sizeof(bound_sizes[0]); s++) {
        size_t n = bound_sizes[s];
        LZ4F_preferences_t p0 = mkprefs(0, 0, 0, 0, 0);
        LZ4F_preferences_t p1 = mkprefs(0, 7, 1, 3, 1);
        LZ4F_preferences_t p2 = mkprefs(0, 5, 0, 2, 0);
        printf("bound_null_%zu %zu\n", n, LZ4F_compressBound(n, NULL));
        printf("bound_p0_%zu %zu\n", n, LZ4F_compressBound(n, &p0));
        printf("bound_p1_%zu %zu\n", n, LZ4F_compressBound(n, &p1));
        printf("bound_p2_%zu %zu\n", n, LZ4F_compressBound(n, &p2));
        printf("fbound_null_%zu %zu\n", n, LZ4F_compressFrameBound(n, NULL));
        printf("fbound_p1_%zu %zu\n", n, LZ4F_compressFrameBound(n, &p1));
        printf("fbound_p2_%zu %zu\n", n, LZ4F_compressFrameBound(n, &p2));
    }

    /* error paths */
    {
        LZ4F_preferences_t p = mkprefs(1, 7, 0, 1, 0);
        size_t b = LZ4F_compressFrameBound(1000, &p);
        size_t n = LZ4F_compressFrame(out, b - 1, data, 1000, &p);
        report("err_frame_bound_minus_1", out, n);
        n = LZ4F_compressFrame(out, b, data, 1000, &p);
        report("err_frame_bound_exact", out, n);
        n = LZ4F_compressFrame(out, 30, data, 1000, NULL);
        report("err_frame_tiny_dst", out, n);
    }
    {
        LZ4F_cctx* c;
        LZ4F_preferences_t p = mkprefs(1, 4, 1, 1, 0);
        size_t n;
        LZ4F_createCompressionContext(&c, LZ4F_VERSION);
        n = LZ4F_flush(c, out, 64, NULL);
        report("err_fresh_flush", out, n);
        n = LZ4F_compressEnd(c, out, 64, NULL);
        report("err_fresh_end", out, n);
        n = LZ4F_compressUpdate(c, out, 1 << 20, data, 10, NULL);
        report("err_fresh_update", out, n);
        n = LZ4F_compressBegin(c, out, 18, NULL);
        report("err_begin_18", out, n);
        n = LZ4F_compressBegin(c, out, 19, &p);
        report("err_begin_19", out, n);
        n = LZ4F_compressUpdate(c, out, LZ4F_compressBound(1000, &p) - 1, data, 1000, NULL);
        report("err_update_bound_minus_1", out, n);
        n = LZ4F_compressBegin(c, out, 19, &p);
        n = LZ4F_compressUpdate(c, out, 100, data, 1000, NULL);
        report("err_update_small_after_begin", out, n);
        n = LZ4F_compressBegin(c, out, 19, &p);
        n = LZ4F_compressUpdate(c, out, LZ4F_compressBound(1000, &p), data, 1000, NULL);
        report("ok_update_buffered", out, n);
        n = LZ4F_flush(c, out, 1000 + 7, NULL);
        report("err_flush_small", out, n);
        n = LZ4F_flush(c, out, 1000 + 8, NULL);
        report("ok_flush_exact", out, n);
        n = LZ4F_compressUpdate(c, out, LZ4F_compressBound(10, &p), data, 10, NULL);
        n = LZ4F_compressEnd(c, out, 7, NULL);
        report("err_end_small", out, n);
        n = LZ4F_compressBegin(c, out, 19, &p);
        n = LZ4F_compressEnd(c, out, 7, NULL);
        report("err_end_cks_small", out, n);
        n = LZ4F_compressEnd(c, out, 8, NULL);
        report("ok_end_again", out, n);
        n = LZ4F_compressEnd(c, out, 64, NULL);
        report("ok_end_after_end", out, n);
        n = LZ4F_compressBegin_usingDict(c, out, 64, dict, (size_t)INT_MAX + 1, &p);
        report("err_dict_too_large", out, n);
        n = LZ4F_uncompressedUpdate(c, out, 999, data, 1000, NULL);
        report("err_uncompressed_small", out, n);
        LZ4F_freeCompressionContext(c);
    }
    {   /* content size mismatch: error reported after the end mark is written */
        LZ4F_cctx* c;
        LZ4F_preferences_t p = mkprefs(1, 4, 1, 0, 0);
        size_t n;
        p.frameInfo.contentSize = 5;
        LZ4F_createCompressionContext(&c, LZ4F_VERSION);
        n = LZ4F_compressBegin(c, out, 64, &p);
        n = LZ4F_compressUpdate(c, out, 64, data, 3, NULL);
        n = LZ4F_compressEnd(c, out, 64, NULL);
        report("err_content_size", out, n);
        n = LZ4F_compressEnd(c, out, 64, NULL);
        report("err_content_size_again", out, n);
        LZ4F_freeCompressionContext(c);
    }
    {   /* The first short linked block should seed the next block. */
        const char src[] = "abcdefghijkzabcdefghijk01234567890123";
        LZ4F_preferences_t p = mkprefs(1, 4, 0, 0, 1);
        LZ4F_compressOptions_t opts = {0};
        LZ4F_cctx* c;
        opts.stableSrc = 1;
        LZ4F_createCompressionContext(&c, LZ4F_VERSION);
        LZ4F_compressBegin(c, out, OUT_CAP, &p);
        LZ4F_compressUpdate(c, out, OUT_CAP, src, 11, &opts);
        size_t n = LZ4F_compressUpdate(c, out, OUT_CAP, src + 11, sizeof(src) - 12, &opts);
        report("linked_short_second", out, n);
        LZ4F_freeCompressionContext(c);
    }
    {
        const int levels[] = {3, 9, 10, 12};
        memset(dict, 'a', sizeof(dict));
        memset(data, 'a', 21);
        LZ4F_CDict* cd = LZ4F_createCDict(dict, sizeof(dict));
        for (size_t i = 0; i < sizeof(levels)/sizeof(levels[0]); i++) {
            LZ4F_preferences_t p = mkprefs(levels[i], 4, 0, 0, 0);
            LZ4F_cctx* c;
            char name[64];
            snprintf(name, sizeof(name), "short_cdict_%d", levels[i]);
            LZ4F_createCompressionContext(&c, LZ4F_VERSION);
            LZ4F_compressBegin_usingCDict(c, out, OUT_CAP, cd, &p);
            LZ4F_compressUpdate(c, out, OUT_CAP, data, 21, NULL);
            size_t n = LZ4F_flush(c, out, OUT_CAP, NULL);
            report(name, out, n);
            LZ4F_freeCompressionContext(c);
        }
        LZ4F_freeCDict(cd);
    }
    free(out);
    free(tmp);
    return 0;
}
