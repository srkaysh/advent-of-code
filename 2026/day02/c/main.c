// Advent of Code 2026 Day 02 — Fulminating Farmland
//
// Waypoints cycle through 6 colors: r(0) o(1) y(2) g(3) b(4) v(5), starting at r(0).
// - Part 1: sums cyclic step distances directly in one pass without a lookup matrix.
// - Part 2: counts each color in O(N), then groups identical colors in O(1) (<= 6 steps)
//   since staying on the current color always yields the maximum step distance of 6.

#include "aoc/aoc_c.h"

// Branchless byte-to-color lookup: stores (color_index + 1) so zero-init marks non-colors.
static const uint8_t COLOR_LUT[256] = {
    ['r'] = 1, ['o'] = 2, ['y'] = 3, ['g'] = 4, ['b'] = 5, ['v'] = 6,
};

static int64_t part1(const char* input, size_t len) {
    int cur = 0; // Robot starts at red (0).
    int64_t total = 0;

    for (size_t i = 0; i < len; ++i) {
        uint8_t code = COLOR_LUT[(unsigned char)input[i]];
        if (!code) continue;
        int target = code - 1;
        int d = target - cur;
        total += (d <= 0) ? (d + 6) : d;
        cur = target;
    }
    return total;
}

static int64_t part2(const char* input, size_t len) {
    int64_t counts[6] = {0};
    for (size_t i = 0; i < len; ++i) {
        uint8_t code = COLOR_LUT[(unsigned char)input[i]];
        if (code) ++counts[code - 1];
    }

    // Consume all initial red instructions first (each moves distance 6).
    int64_t total = 6 * counts[0];
    counts[0] = 0;
    int cur = 0;

    // From `cur`, pick the furthest available color scanning backwards (offset 1..5);
    // once reached at distance (6 - offset), exhaust all remaining copies at distance 6.
    for (;;) {
        int next = -1;
        int offset = 0;
        for (int d = 1; d < 6; ++d) {
            int cand = (cur + 6 - d) % 6;
            if (counts[cand] > 0) {
                next = cand;
                offset = d;
                break;
            }
        }
        if (next < 0) break;
        total += 6 * counts[next] - offset;
        counts[next] = 0;
        cur = next;
    }
    return total;
}

static int test_examples(void) {
    static const struct {
        int part;
        const char* program;
        int64_t expected;
    } cases[] = {
        {1, "obbvb", 16},
        {1, "roygbv", 11},
        {1, "vbgyor", 30},
        {1, "vvvvvv", 35},
        {2, "vrvbvg", 33},
        {2, "groovyyoyo", 55},
        {2, "roygbvroygbvroygbv", 103},
    };

    for (size_t i = 0; i < sizeof(cases) / sizeof(cases[0]); ++i) {
        size_t n = strlen(cases[i].program);
        int64_t got = (cases[i].part == 1) ? part1(cases[i].program, n)
                                           : part2(cases[i].program, n);
        if (got != cases[i].expected) {
            fprintf(stderr, "FAIL Part %d (%s): expected %" PRId64 ", got %" PRId64 "\n",
                    cases[i].part, cases[i].program, cases[i].expected, got);
            return 1;
        }
    }
    return 0;
}

int main(int argc, char** argv) {
#ifdef AOC_DAY_DIR
    const char* day_dir = AOC_DAY_DIR;
#else
    const char* day_dir = "..";
#endif
    return aoc_run_day(argc, argv, day_dir, part1, part2, "16", "32", test_examples);
}
