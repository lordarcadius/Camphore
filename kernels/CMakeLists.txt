cmake_minimum_required(VERSION 3.22)
project(camphore_kernels C)

add_library(camphore_kernels STATIC src/abi_version.c)
target_include_directories(camphore_kernels PUBLIC include)
install(TARGETS camphore_kernels ARCHIVE DESTINATION lib)
