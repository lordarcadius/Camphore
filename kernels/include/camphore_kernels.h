#ifndef CAMPHORE_KERNELS_H
#define CAMPHORE_KERNELS_H

#include <stdint.h>

/*
 * Every function returns 0, or a negative Halide error code.
 * Images are rows of pixels with no padding between them.
 * Pointers must not be null. Halide takes a null image as a size query and returns 0.
 */

/* Adds offset to each pixel. The result stops at 65535. */
int32_t camphore_add_offset(const uint16_t *input, uint16_t offset, uint16_t *output, int32_t width, int32_t height);

#endif
