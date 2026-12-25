#ifndef KALLOC_H
#define KALLOC_H

#include <stddef.h>
#include <stdint.h>

#if defined(__STDC_VERSION__) && __STDC_VERSION__ >= 199901L
#define __KALLOC_RESTRICT restrict
#elif defined(__GNUC__) || defined(__clang__)
#define __KALLOC_RESTRICT __restrict__
#elif defined(_MSC_VER)
#define __KALLOC_RESTRICT __restrict
#else
#define __KALLOC_RESTRICT
#endif

#if defined(__cplusplus) && (__cplusplus >= 201103L)
#define __KALLOC_ALIGNAS(x) alignas(x)
#elif defined(__STDC_VERSION__) && (__STDC_VERSION__ >= 202311L)
#define __KALLOC_ALIGNAS(x) alignas(x)
#elif defined(__STDC_VERSION__) && (__STDC_VERSION__ >= 201112L)
#define __KALLOC_ALIGNAS(x) _Alignas(x)
#elif defined(_MSC_VER)
#define __KALLOC_ALIGNAS(x) __declspec(align(x))
#elif defined(__GNUC__) || defined(__clang__)
#define __KALLOC_ALIGNAS(x) __attribute__((aligned(x)))
#else
#error "No alignment specifier supported on this compiler"
#endif

typedef enum {
    // I/O error. Use `errno` to retrieve more details.
    KALLOC_ERR_IO = -1,

    // Out of reserved memory.
    KALLOC_ERR_OUT_OF_MEMORY = -2,

    // Address overflow.
    KALLOC_ERR_ADDR_OVERFLOW = -3,
} kalloc_err_t;

typedef struct {
    // see ../src/capi.rs
    void* opaque[5];
} kalloc_t;

// TASK(20261224-135038)
int kalloc_new(size_t pages, kalloc_t* out);
void* kalloc_alloc(kalloc_t* __KALLOC_RESTRICT kalloc, size_t size,
                   size_t align, int* __KALLOC_RESTRICT err_out);
size_t kalloc_get_mark(kalloc_t* kalloc);
void kalloc_rewind(kalloc_t* kalloc, size_t mark);
int kalloc_trim(kalloc_t* kalloc);
void kalloc_destroy(kalloc_t* kalloc);

#endif /* KALLOC_H */
