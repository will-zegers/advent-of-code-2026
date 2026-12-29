cmake_minimum_required(VERSION 3.10)

set(PROJECT partridge)
project(${PROJECT})

include_directories(${CMAKE_SOURCE_DIR}/include)

add_executable(
  ${PROJECT}

  ${CMAKE_SOURCE_DIR}/src/main.c
  ${CMAKE_SOURCE_DIR}/src/partridge.c
)

add_executable(
  ${PROJECT}_test

  ${CMAKE_SOURCE_DIR}/src/test.c
  ${CMAKE_SOURCE_DIR}/src/partridge.c
)
