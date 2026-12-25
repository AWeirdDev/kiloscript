#ifndef KALIGNOF
#if defined(__STDC_VERSION__) && __STDC_VERSION__ >= 202311L
#define KALIGNOF(T) alignof(T)
#elif defined(__STDC_VERSION__) && __STDC_VERSION__ >= 201112L
#define KALIGNOF(T) _Alignof(T)
#elif defined(__GNUC__) || defined(__clang__)
#define KALIGNOF(T) __alignof__(T)
#elif defined(_MSC_VER)
#define KALIGNOF(T) __alignof(T)
#else
#include <stddef.h>
#define KALIGNOF(T) \
    offsetof(       \
        struct {    \
            char c; \
            T d;    \
        },          \
        d)
#endif
#endif

#ifndef KNORETURN
#define KNORETURN _Noreturn
#endif
