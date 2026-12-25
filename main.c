#include <assert.h>
#include <stdio.h>

#include "crates/kilo-alloc/include/kalloc.h"
#define KALLOC_COL_IMPLEMENTATION
#include "./lib/kalloc_col.h"

KDEFINE_SPARSE_DA(int, my_da);

int main(void) {
    my_da da = {0};

    kalloc_t kalloc;
    int res = kalloc_new(10, &kalloc);
    assert(res == 0);

    for (size_t i = 0; i < 100; i++) {
        my_da_push(&da, &kalloc, 69);
    }

    printf("0 of da:     %i\n", *my_da_get(&da, 0));
    printf("da.len =     %zu\n", da.len);
    printf("da.seg_cnt = %zu\n", da.seg_cnt);
}
