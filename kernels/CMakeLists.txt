cmake_minimum_required(VERSION 3.28)
project(camphore_kernels C CXX)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED YES)
set(CMAKE_CXX_EXTENSIONS NO)

find_package(Halide 22.1.0 EXACT REQUIRED)

add_halide_generator(camphore_generators SOURCES generators/add_offset.cpp)
add_halide_library(add_offset FROM camphore_generators)

add_library(camphore_kernels STATIC src/camphore_kernels.c)
target_include_directories(camphore_kernels PUBLIC include)
target_link_libraries(camphore_kernels PRIVATE add_offset)

install(TARGETS camphore_kernels add_offset add_offset.runtime ARCHIVE DESTINATION lib)
