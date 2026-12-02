cmake_minimum_required(VERSION 3.20)
project(advent_of_code LANGUAGES C CXX)

set(CMAKE_EXPORT_COMPILE_COMMANDS ON)
enable_testing()

# Shared header-only C++23 & C17 AoC utilities
add_library(aoc_headers INTERFACE)
target_include_directories(aoc_headers INTERFACE "${CMAKE_SOURCE_DIR}/libs/cpp/include")

function(aoc_apply_flags target_name is_cpp)
    if(is_cpp)
        set_target_properties(${target_name} PROPERTIES
            CXX_STANDARD 23
            CXX_STANDARD_REQUIRED ON
            CXX_EXTENSIONS OFF
        )
    else()
        set_target_properties(${target_name} PROPERTIES
            C_STANDARD 17
            C_STANDARD_REQUIRED ON
            C_EXTENSIONS OFF
        )
    endif()

    target_compile_options(${target_name} PRIVATE
        -Wall
        -Wextra
        -Wpedantic
        -Werror=return-type
        $<$<CONFIG:Debug>:-g -O1 -fsanitize=address,undefined -fno-omit-frame-pointer>
        $<$<CONFIG:Release>:-O3 -DNDEBUG>
    )
    target_link_options(${target_name} PRIVATE
        $<$<CONFIG:Debug>:-fsanitize=address,undefined>
    )
endfunction()

# Shared library unit tests
add_executable(cpp_utils_test tests/cpp_utils_test.cpp)
target_link_libraries(cpp_utils_test PRIVATE aoc_headers)
aoc_apply_flags(cpp_utils_test TRUE)
add_test(NAME cpp_utils_test COMMAND cpp_utils_test)

add_executable(c_utils_test tests/c_utils_test.c)
target_link_libraries(c_utils_test PRIVATE aoc_headers)
aoc_apply_flags(c_utils_test FALSE)
add_test(NAME c_utils_test COMMAND c_utils_test)

# Auto-discover all YYYY/dayXX/cpp/main.cpp and YYYY/dayXX/c/main.c solutions
file(GLOB CPP_SOLUTIONS CONFIGURE_DEPENDS "${CMAKE_SOURCE_DIR}/20*/*/cpp/main.cpp")
foreach(src ${CPP_SOLUTIONS})
    get_filename_component(lang_dir "${src}" DIRECTORY)
    get_filename_component(day_dir "${lang_dir}" DIRECTORY)
    get_filename_component(day_name "${day_dir}" NAME)
    get_filename_component(year_dir "${day_dir}" DIRECTORY)
    get_filename_component(year_name "${year_dir}" NAME)

    set(target_name "aoc_${year_name}_${day_name}_cpp")
    add_executable(${target_name} "${src}")
    target_link_libraries(${target_name} PRIVATE aoc_headers)
    target_compile_definitions(${target_name} PRIVATE AOC_DAY_DIR="${day_dir}")
    aoc_apply_flags(${target_name} TRUE)
endforeach()

file(GLOB C_SOLUTIONS CONFIGURE_DEPENDS "${CMAKE_SOURCE_DIR}/20*/*/c/main.c")
foreach(src ${C_SOLUTIONS})
    get_filename_component(lang_dir "${src}" DIRECTORY)
    get_filename_component(day_dir "${lang_dir}" DIRECTORY)
    get_filename_component(day_name "${day_dir}" NAME)
    get_filename_component(year_dir "${day_dir}" DIRECTORY)
    get_filename_component(year_name "${year_dir}" NAME)

    set(target_name "aoc_${year_name}_${day_name}_c")
    add_executable(${target_name} "${src}")
    target_link_libraries(${target_name} PRIVATE aoc_headers)
    target_compile_definitions(${target_name} PRIVATE AOC_DAY_DIR="${day_dir}")
    aoc_apply_flags(${target_name} FALSE)
endforeach()
