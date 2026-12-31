/* Random stress test with its own tiny memlib. Independent of the handout. */
#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

extern int mm_init(void);
extern void *mm_malloc(size_t size);
extern void mm_free(void *p);
extern void *mm_realloc(void *p, size_t size);
extern int mm_check(void);

#define MAX_HEAP (20 * (1 << 20))
static _Alignas(16) char heap[MAX_HEAP];
static char *brk_ptr = heap;

void *mem_sbrk(int incr) {
    if (incr < 0 || brk_ptr + incr > heap + MAX_HEAP)
        return (void *)-1;
    char *old = brk_ptr;
    brk_ptr += incr;
    return old;
}
void *mem_heap_lo(void) { return heap; }
void *mem_heap_hi(void) { return brk_ptr - 1; }

#define SLOTS 256

static void verify(const unsigned char *p, size_t n, int tag) {
    for (size_t i = 0; i < n; i++)
        assert(p[i] == (unsigned char)tag);
}

int main(void) {
    for (unsigned seed = 1; seed <= 100; seed++) {
        unsigned char *ptr[SLOTS] = {0};
        size_t len[SLOTS] = {0};
        srand(seed);
        brk_ptr = heap;
        assert(mm_init() == 0);
        for (int op = 0; op < 5000; op++) {
            int i = rand() % SLOTS;
            size_t n = (size_t)(rand() % (rand() % 10 == 0 ? 20000 : 200));
            if (ptr[i] == NULL) {
                ptr[i] = mm_malloc(n);
                if (ptr[i] == NULL) { assert(n == 0); continue; }
            } else if (rand() % 2) {
                verify(ptr[i], len[i], i);
                mm_free(ptr[i]);
                ptr[i] = NULL;
                len[i] = 0;
                assert(mm_check() == 0);
                continue;
            } else {
                unsigned char *q = mm_realloc(ptr[i], n);
                if (n == 0) { ptr[i] = NULL; len[i] = 0; assert(mm_check() == 0); continue; }
                assert(q != NULL);
                verify(q, n < len[i] ? n : len[i], i);
                ptr[i] = q;
            }
            assert((uintptr_t)ptr[i] % 8 == 0);
            len[i] = n;
            memset(ptr[i], i, n);
            assert(mm_check() == 0);
        }
        for (int i = 0; i < SLOTS; i++)
            if (ptr[i]) verify(ptr[i], len[i], i);
    }
    puts("stress test passed");
    return 0;
}
