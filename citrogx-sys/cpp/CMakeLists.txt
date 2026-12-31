cmake_minimum_required(VERSION 3.21)
project(citrogx_shim LANGUAGES C CXX)

set(CITROGX_DIR "${CMAKE_CURRENT_SOURCE_DIR}/../../external/CitroGX")
add_subdirectory("${CITROGX_DIR}" "${CMAKE_CURRENT_BINARY_DIR}/CitroGX")

add_library(cgxshim STATIC shim.cpp atomic_shim.c)
target_link_libraries(cgxshim PUBLIC CitroGX::CitroGX)
