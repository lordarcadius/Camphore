#include "camphore_kernels.h"

#include "HalideRuntime.h"
#include "add_offset.h"

/* Halide's own handler aborts the process. Every function here sets this one first, so a failing kernel returns its error code. */
static void print_error(void *user_context, const char *message) {
    halide_print(user_context, message);
}

int32_t camphore_add_offset(const uint16_t *input, uint16_t offset, uint16_t *output, int32_t width, int32_t height) {
    const struct halide_type_t u16 = {.code = halide_type_uint, .bits = 16};
    halide_dimension_t shape[] = {{.extent = width, .stride = 1}, {.extent = height, .stride = width}};
    halide_buffer_t in = {.host = (uint8_t *)input, .type = u16, .dimensions = 2, .dim = shape};
    halide_buffer_t out = {.host = (uint8_t *)output, .type = u16, .dimensions = 2, .dim = shape};
    halide_set_error_handler(print_error);
    return add_offset(&in, offset, &out);
}
