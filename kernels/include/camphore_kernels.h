#ifndef CAMPHORE_KERNELS_H
#define CAMPHORE_KERNELS_H

#include <stdint.h>

/* Goes up when a function in this header changes its signature or meaning. */
#define CAMPHORE_KERNELS_ABI_VERSION 1

uint32_t camphore_kernels_abi_version(void);

#endif
