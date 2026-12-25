#ifndef KALLOC_COL_H
#define KALLOC_COL_H

#include <assert.h>
#include <stddef.h>
#include <stdint.h>
#include <string.h>

#if defined(_MSC_VER) && !defined(__clang__)
#include <intrin.h>
#endif

// Biggest k where 2^k <= x.
//
// Safety:
// x must not be 0.
static inline unsigned klog2_floor(size_t x) {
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

#ifdef KALLOC_COL_IMPLEMENTATION

#include "../crates/kilo-alloc/include/kalloc.h"

#define KPANIC_IMPLEMENTATION
#include "./kpanic.h"
#include "./kutils.h"

// sparse dynamic array ==

#define KALLOC_SPARSE_DA_FIRST_SIZE (8)
#define KALLOC_SPARSE_DA_FIRST_SIZE_LOG2 (3)

#define KDEFINE_SPARSE_DA(T, Name)                                           \
    typedef struct {                                                         \
        size_t len;                                                          \
        size_t seg_cnt;                                                      \
        size_t table_cap;                                                    \
        T** table;                                                           \
    } Name;                                                                  \
                                                                             \
    static inline Name Name##_new(void) {                                    \
        Name da;                                                             \
        memset(&da, 0, sizeof(da));                                          \
        return da;                                                           \
    }                                                                        \
                                                                             \
    static inline T* Name##_get(Name* da, size_t index) {                    \
        /*assert(index < da->len); */                                        \
        size_t j = index + KALLOC_SPARSE_DA_FIRST_SIZE;                      \
        size_t seg_id = klog2_floor(j) - KALLOC_SPARSE_DA_FIRST_SIZE_LOG2;   \
        size_t offset = j - ((size_t)KALLOC_SPARSE_DA_FIRST_SIZE << seg_id); \
        return &da->table[seg_id][offset];                                   \
    }                                                                        \
                                                                             \
    static inline void Name##_push(Name* da, kalloc_t* alloc, T data) {      \
        if (da->table == NULL) {                                             \
            int err;                                                         \
            void* ptr =                                                      \
                kalloc_alloc(alloc, 8 * sizeof(T*), KALIGNOF(T*), &err);     \
            if (ptr == NULL) {                                               \
                kpanic();                                                    \
            }                                                                \
            da->table = (T**)ptr;                                            \
            da->table_cap = 8;                                               \
        }                                                                    \
                                                                             \
        size_t seg_id = klog2_floor(da->len + KALLOC_SPARSE_DA_FIRST_SIZE) - \
                        KALLOC_SPARSE_DA_FIRST_SIZE_LOG2;                    \
                                                                             \
        if (seg_id == da->seg_cnt) {                                         \
            if (da->seg_cnt == da->table_cap) {                              \
                int err;                                                     \
                void* ptr =                                                  \
                    kalloc_alloc(alloc, da->table_cap * 2 * sizeof(T*),      \
                                 KALIGNOF(T*), &err);                        \
                if (ptr == NULL) {                                           \
                    kpanic();                                                \
                }                                                            \
                memcpy(ptr, da->table, da->table_cap * sizeof(T*));          \
                da->table = (T**)ptr;                                        \
                da->table_cap *= 2;                                          \
            }                                                                \
                                                                             \
            size_t seg_len = (size_t)KALLOC_SPARSE_DA_FIRST_SIZE << seg_id;  \
            int err;                                                         \
            void* ptr =                                                      \
                kalloc_alloc(alloc, seg_len * sizeof(T), KALIGNOF(T), &err); \
            if (ptr == NULL) {                                               \
                kpanic();                                                    \
            }                                                                \
            da->table[seg_id] = (T*)ptr;                                     \
            da->seg_cnt += 1;                                                \
        }                                                                    \
                                                                             \
        da->len += 1;                                                        \
        memcpy(Name##_get(da, da->len - 1), &data, sizeof(data));            \
    }                                                                        \
                                                                             \
    static inline void Name##_pop(Name* da) {                                \
        assert(da->len > 0);                                                 \
        da->len -= 1;                                                        \
    }

// == sparse dynamic array

#endif /* KALLOC_COL_IMPLEMENTATION */

#endif /* KALLOC_COL_H */
