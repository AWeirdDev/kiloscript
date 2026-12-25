#include <assert.h>
#include <errno.h>
#include <stdio.h>

#include "../include/kalloc.h"

int main(void) {
    kalloc_t alloc;
    int result = kalloc_new(1, &alloc);
    assert(result == 0);

    int err;
    void* ptr = kalloc_alloc(&alloc, 100, _Alignof(int), &err);
    if (ptr == NULL) {
        printf("error: %i\n", errno);
        return 1;
    }

    kalloc_destroy(&alloc);

    printf("c api ok!\n");
    return 0;
}
