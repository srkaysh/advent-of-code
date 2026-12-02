#pragma once

#include <ctype.h>
#include <inttypes.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

typedef struct {
    int64_t x;
    int64_t y;
} aoc_point_t;

static const aoc_point_t AOC_DIRS4[4] = {{0, -1}, {1, 0}, {0, 1}, {-1, 0}};
static const aoc_point_t AOC_DIRS8[8] = {
    {0, -1}, {1, -1}, {1, 0}, {1, 1}, {0, 1}, {-1, 1}, {-1, 0}, {-1, -1}};

static inline uint64_t aoc_now_ns(void) {
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return (uint64_t)ts.tv_sec * 1000000000ULL + (uint64_t)ts.tv_nsec;
}

static inline void aoc_print_duration(uint64_t ns) {
    if (ns < 1000ULL) {
        printf("%llu ns", (unsigned long long)ns);
    } else if (ns < 1000000ULL) {
        printf("%.2f µs", (double)ns / 1e3);
    } else if (ns < 1000000000ULL) {
        printf("%.2f ms", (double)ns / 1e6);
    } else {
        printf("%.3f s", (double)ns / 1e9);
    }
}

static inline void aoc_print_i64(int part, int64_t ans, uint64_t ns) {
    printf("Part %d: %lld (", part, (long long)ans);
    aoc_print_duration(ns);
    printf(")\n");
}

static inline void aoc_print_str(int part, const char* ans, uint64_t ns) {
    printf("Part %d: %s (", part, ans);
    aoc_print_duration(ns);
    printf(")\n");
}

static inline char* aoc_read_file(const char* path, size_t* out_len) {
    FILE* f = fopen(path, "rb");
    if (!f) {
        fprintf(stderr, "Failed to open input file: %s\n", path);
        exit(1);
    }
    if (fseek(f, 0, SEEK_END) != 0) {
        fclose(f);
        exit(1);
    }
    long sz = ftell(f);
    if (sz < 0) {
        fclose(f);
        exit(1);
    }
    rewind(f);
    char* buf = (char*)malloc((size_t)sz + 1);
    if (!buf) {
        fclose(f);
        exit(1);
    }
    size_t n = fread(buf, 1, (size_t)sz, f);
    buf[n] = '\0';
    fclose(f);
    if (out_len) *out_len = n;
    return buf;
}

static inline int64_t aoc_gcd(int64_t a, int64_t b) {
    if (a < 0) a = -a;
    if (b < 0) b = -b;
    while (b != 0) {
        int64_t t = a % b;
        a = b;
        b = t;
    }
    return a;
}

static inline int64_t aoc_lcm(int64_t a, int64_t b) {
    if (a == 0 || b == 0) return 0;
    int64_t g = aoc_gcd(a, b);
    int64_t aa = a < 0 ? -a : a;
    int64_t bb = b < 0 ? -b : b;
    return (aa / g) * bb;
}

static inline bool aoc_file_exists(const char* path) {
    FILE* f = fopen(path, "rb");
    if (f) {
        fclose(f);
        return true;
    }
    return false;
}

static inline void aoc_resolve_args(int argc, char** argv, const char* day_dir, bool* is_test,
                                    bool* use_sample, int* only_part, char* out_path,
                                    size_t out_cap) {
    *is_test = false;
    *use_sample = false;
    *only_part = 0;
    const char* custom_input = NULL;

    for (int i = 1; i < argc; ++i) {
        if (strcmp(argv[i], "--test") == 0 || strcmp(argv[i], "-t") == 0) {
            *is_test = true;
            *use_sample = true;
        } else if (strcmp(argv[i], "--sample") == 0 || strcmp(argv[i], "-s") == 0) {
            *use_sample = true;
        } else if ((strcmp(argv[i], "--input") == 0 || strcmp(argv[i], "-i") == 0) &&
                   i + 1 < argc) {
            custom_input = argv[++i];
        } else if ((strcmp(argv[i], "--part") == 0 || strcmp(argv[i], "-p") == 0) &&
                   i + 1 < argc) {
            *only_part = atoi(argv[++i]);
        } else {
            custom_input = argv[i];
        }
    }

    const char* fname = *use_sample ? "sample.txt" : "input.txt";
    if (custom_input != NULL) {
        snprintf(out_path, out_cap, "%s", custom_input);
    } else if (aoc_file_exists(fname)) {
        snprintf(out_path, out_cap, "%s", fname);
    } else if (day_dir != NULL) {
        snprintf(out_path, out_cap, "%s/%s", day_dir, fname);
    } else {
        snprintf(out_path, out_cap, "%s", fname);
    }
}

typedef int64_t (*aoc_part_fn)(const char* input, size_t len);
typedef int (*aoc_test_fn)(void);

// Unified C runner: parses CLI flags (--test, --sample, --input, --part),
// loads the resolved input file, times each requested part, and checks sample expectations.
static inline int aoc_run_day(int argc, char** argv, const char* day_dir, aoc_part_fn part1,
                              aoc_part_fn part2, const char* expected_p1, const char* expected_p2,
                              aoc_test_fn extra_tests) {
    bool is_test = false;
    bool use_sample = false;
    int only_part = 0;
    char input_path[1024];

    aoc_resolve_args(argc, argv, day_dir, &is_test, &use_sample, &only_part, input_path,
                     sizeof(input_path));

    size_t len = 0;
    char* input = aoc_read_file(input_path, &len);
    int exit_code = 0;

    const struct {
        int num;
        aoc_part_fn fn;
        const char* expected;
    } parts[2] = {
        {1, part1, expected_p1},
        {2, part2, expected_p2},
    };

    for (size_t i = 0; i < 2; ++i) {
        if (only_part != 0 && only_part != parts[i].num) continue;
        uint64_t t0 = aoc_now_ns();
        int64_t ans = parts[i].fn(input, len);
        uint64_t dt = aoc_now_ns() - t0;
        aoc_print_i64(parts[i].num, ans, dt);

        if (is_test && parts[i].expected != NULL) {
            char buf[64];
            snprintf(buf, sizeof(buf), "%" PRId64, ans);
            if (strcmp(buf, parts[i].expected) != 0) {
                fprintf(stderr, "FAIL Part %d: expected %s, got %s\n", parts[i].num,
                        parts[i].expected, buf);
                exit_code = 1;
            }
        }
    }

    if (is_test && extra_tests != NULL) {
        exit_code |= extra_tests();
    }

    free(input);
    return exit_code;
}
