/* Generates the multi-block streaming byte fixtures used by
 * `fast_continue_multiblock_matches_upstream_bytes` in src/sys.rs.
 *
 * Each block is copied into its own allocation so dictEnd != source and
 * upstream selects the `usingExtDict` path — the model this copy-based Rust
 * port mirrors (LZ4_compress_fast_continue keeps a copy of each block).
 *
 * Build & run:
 *   cc -O2 -I upstream/lz4/lib tools/upstream_stream_fixtures.c \
 *      upstream/lz4/lib/lz4.c -o /tmp/gen_stream
 *   /tmp/gen_stream tests/fixtures/blosc2_rust_source_lz4_dict_case7.input \
 *                   tests/fixtures/blosc2_rust_source_lz4_dict_case7.dict \
 *                   tests/fixtures
 */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "../upstream/lz4/lib/lz4.h"
static void dump(const char* path, const unsigned char* d, int n){
    FILE* f=fopen(path,"wb"); if(!f){perror(path);exit(2);} fwrite(d,1,n,f); fclose(f);
    printf("%s -> %d bytes\n", path, n);
}
static unsigned char* slurp(const char* path, size_t* len){
    FILE* f=fopen(path,"rb"); if(!f){perror(path);exit(2);}
    fseek(f,0,SEEK_END); long n=ftell(f); fseek(f,0,SEEK_SET);
    unsigned char* b=malloc(n); if(fread(b,1,n,f)!=(size_t)n){exit(3);} fclose(f); *len=n; return b;
}
int main(int argc, char** argv){
    size_t ilen; unsigned char* input = slurp(argv[1], &ilen);
    size_t dlen; unsigned char* dict = slurp(argv[2], &dlen);
    const char* outdir = argv[3];
    int half = (int)(ilen/2);
    int rest = (int)ilen - half;
    char p[512];
    /* SEPARATE buffers: copy each block into its own allocation so dictEnd != source (extDict). */
    unsigned char* blk1 = malloc(half);   memcpy(blk1, input, half);
    unsigned char* blk2 = malloc(rest);   memcpy(blk2, input+half, rest);
    {
        LZ4_stream_t* s = LZ4_createStream();
        unsigned char* o1 = malloc(LZ4_compressBound(half));
        unsigned char* o2 = malloc(LZ4_compressBound(rest));
        int c1 = LZ4_compress_fast_continue(s,(const char*)blk1,(char*)o1,half,LZ4_compressBound(half),1);
        int c2 = LZ4_compress_fast_continue(s,(const char*)blk2,(char*)o2,rest,LZ4_compressBound(rest),1);
        snprintf(p,sizeof p,"%s/stream_nodict_2block.b1",outdir); dump(p,o1,c1);
        snprintf(p,sizeof p,"%s/stream_nodict_2block.b2",outdir); dump(p,o2,c2);
        LZ4_freeStream(s);
    }
    {
        LZ4_stream_t* s = LZ4_createStream();
        LZ4_loadDict(s,(const char*)dict,(int)dlen);
        unsigned char* o1 = malloc(LZ4_compressBound(half));
        unsigned char* o2 = malloc(LZ4_compressBound(rest));
        int c1 = LZ4_compress_fast_continue(s,(const char*)blk1,(char*)o1,half,LZ4_compressBound(half),1);
        int c2 = LZ4_compress_fast_continue(s,(const char*)blk2,(char*)o2,rest,LZ4_compressBound(rest),1);
        snprintf(p,sizeof p,"%s/stream_dict_2block.b1",outdir); dump(p,o1,c1);
        snprintf(p,sizeof p,"%s/stream_dict_2block.b2",outdir); dump(p,o2,c2);
        LZ4_freeStream(s);
    }
    return 0;
}
