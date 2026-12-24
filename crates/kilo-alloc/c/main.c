#include <assert.h>
#include <stdio.h>

#include "../include/kalloc.h"

int main(void) {
    kalloc_t* alloc = kalloc_new(1);

    int err;
    void* ptr = kalloc_alloc(alloc, 100, &err);
    assert(ptr != NULL);

    int result = kalloc_destroy(alloc);
    assert(result == 0);

    printf("c api ok!\n");
    return 0;
}
