/*
    kalloc_col.h - Collections built on top of kalloc
 */

#ifndef KALLOC_COL_H
#define KALLOC_COL_H

#include <math.h>

#include "./kalloc.h"

#define KALLOC_COL_IMPLEMENTATION
#ifdef KALLOC_COL_IMPLEMENTATION

#define T int

typedef struct {
    size_t len;
    size_t seg_cnt;
    size_t** table;
} kc_sparse_list;
#include <assert.h>
#include <stddef.h>

#if defined(_MSC_VER) && !defined(__clang__)
#include <intrin.h>
#endif

// Biggest k where 2^k <= x.
//
// Safety:
// x must not be 0.
static inline unsigned log2_floor(size_t x) {
    assert(x != 0);

#if defined(__GNUC__) || defined(__clang__)
    return (unsigned)(sizeof(unsigned long long) * 8 - 1) -
           (unsigned)__builtin_clzll((unsigned long long)x);
#elif defined(_MSC_VER) && defined(_WIN64)
    unsigned long k;
    _BitScanReverse64(&k, x);
    return (unsigned)k;
#elif defined(_MSC_VER)
    unsigned long k;
    _BitScanReverse(&k, (unsigned long)x);
    return (unsigned)k;
#else
    // slow path
    unsigned k = 0;
    while (x >>= 1) k++;
    return k;
#endif
}

T* kc_sparse_list_get(kc_sparse_list* list, size_t index) {
    size_t k = log2_floor(list->len + 8);
}

#endif /* KALLOC_COL_IMPLEMENTATION */

#endif /* KALLOC_COL_H */
