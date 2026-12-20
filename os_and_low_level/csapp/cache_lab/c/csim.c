#include "cachelab.h"
#include <getopt.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

typedef struct {
    int valid;
    uint64_t tag;
    uint64_t last_used;
} line_t;

typedef enum { HIT, MISS, MISS_EVICTION } result_t;

static line_t *cache;
static int s_bits, assoc, b_bits;
static uint64_t tick;
static int hits, misses, evictions;

static result_t access_cache(uint64_t addr) {
    uint64_t set_idx = (addr >> b_bits) & ((1ULL << s_bits) - 1);
    uint64_t tag = addr >> (s_bits + b_bits);
    line_t *set = cache + set_idx * assoc;
    line_t *victim = set;

    tick++;

    for (int i = 0; i < assoc; i++) {
        if (set[i].valid && set[i].tag == tag) {
            set[i].last_used = tick;
            hits++;
            return HIT;
        }
    }

    misses++;
    for (int i = 0; i < assoc; i++) {
        if (!set[i].valid) {
            victim = &set[i];
            break;
        }
        if (set[i].last_used < victim->last_used)
            victim = &set[i];
    }

    result_t res = victim->valid ? MISS_EVICTION : MISS;
    if (victim->valid)
        evictions++;

    victim->valid = 1;
    victim->tag = tag;
    victim->last_used = tick;
    return res;
}

static void usage(const char *prog) {
    fprintf(stderr, "Usage: %s [-hv] -s <s> -E <E> -b <b> -t <tracefile>\n", prog);
}

int main(int argc, char **argv) {
    int verbose = 0, opt;
    const char *trace_path = NULL;

    s_bits = b_bits = assoc = -1;
    while ((opt = getopt(argc, argv, "hvs:E:b:t:")) != -1) {
        switch (opt) {
        case 'h': usage(argv[0]); return 0;
        case 'v': verbose = 1; break;
        case 's': s_bits = atoi(optarg); break;
        case 'E': assoc = atoi(optarg); break;
        case 'b': b_bits = atoi(optarg); break;
        case 't': trace_path = optarg; break;
        default: usage(argv[0]); return 1;
        }
    }
    if (s_bits < 0 || b_bits < 0 || assoc <= 0 || !trace_path) {
        usage(argv[0]);
        return 1;
    }

    FILE *fp = fopen(trace_path, "r");
    if (!fp) {
        perror(trace_path);
        return 1;
    }

    cache = calloc((size_t)(1ULL << s_bits) * assoc, sizeof(line_t));
    if (!cache) {
        fclose(fp);
        return 1;
    }

    char buf[256];
    while (fgets(buf, sizeof buf, fp)) {
        char op;
        unsigned long long addr;
        int size;

        if (buf[0] != ' ')
            continue;
        if (sscanf(buf, " %c %llx,%d", &op, &addr, &size) != 3)
            continue;

        static const char *names[] = {"hit", "miss", "miss eviction"};
        result_t r1 = access_cache(addr);
        if (verbose)
            printf("%c %llx,%d %s", op, addr, size, names[r1]);
        if (op == 'M') {
            result_t r2 = access_cache(addr);
            if (verbose)
                printf(" %s", names[r2]);
        }
        if (verbose)
            printf("\n");
    }

    printSummary(hits, misses, evictions);
    free(cache);
    fclose(fp);
    return 0;
}
