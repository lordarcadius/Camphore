#include "camphore_kernels.h"

#include "HalideRuntime.h"
#include "add_offset.h"

/* Replaces Halide's handler, which aborts the process. The failing kernel still returns its error code. */
void halide_error(void *user_context, const char *message) {
    halide_print(user_context, message);
}

int32_t camphore_add_offset(const uint16_t *input, uint16_t offset, uint16_t *output, int32_t width, int32_t height) {
    const struct halide_type_t u16 = {.code = halide_type_uint, .bits = 16};
    halide_dimension_t shape[] = {{.extent = width, .stride = 1}, {.extent = height, .stride = width}};
    halide_buffer_t in = {.host = (uint8_t *)input, .type = u16, .dimensions = 2, .dim = shape};
    halide_buffer_t out = {.host = (uint8_t *)output, .type = u16, .dimensions = 2, .dim = shape};
    return add_offset(&in, offset, &out);
}
