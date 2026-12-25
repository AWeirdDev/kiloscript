#ifndef KPANIC_H
#define KPANIC_H

#include <stdio.h>
#include <stdlib.h>

#include "./kutils.h"

#if defined(__APPLE__)
#endif

KNORETURN void kpanic(void);

#ifdef KPANIC_IMPLEMENTATION
KNORETURN void kpanic(void) {
    fprintf(stderr, "program panicked\n");
    exit(-1);
}
#endif

#endif
