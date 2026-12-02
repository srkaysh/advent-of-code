#include "aoc/aoc_c.h"

#include <assert.h>
#include <stdio.h>

int main(void) {
    assert(aoc_gcd(24, -36) == 12);
    assert(aoc_lcm(12, 18) == 36);
    assert(AOC_DIRS4[0].x == 0 && AOC_DIRS4[0].y == -1);
    assert(AOC_DIRS8[1].x == 1 && AOC_DIRS8[1].y == -1);

    uint64_t t0 = aoc_now_ns();
    uint64_t t1 = aoc_now_ns();
    assert(t1 >= t0);

    bool is_test = false;
    bool use_sample = false;
    int part = 0;
    char path[256];
    char* argv[] = {(char*)"prog", (char*)"--test", (char*)"--part", (char*)"1"};
    aoc_resolve_args(4, argv, "2026/day01", &is_test, &use_sample, &part, path, sizeof(path));
    assert(is_test && use_sample && part == 1);
    assert(strcmp(path, "2026/day01/sample.txt") == 0);

    printf("c_utils_test passed\n");
    return 0;
}
