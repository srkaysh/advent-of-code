// Advent of Code 2026 Day 01 — Dusty Shed
//
// Finds the product of the 3 most frequent (Part 1) or 3 least frequent (Part 2) IDs.
// Uses a 4 KiB stack table for IDs in [0, 1024) (zero heap allocations on small IDs)
// and spills to a compact open-addressed hash table only when out-of-range IDs appear.

#include "aoc/aoc_c.h"

#define DIRECT_RANGE 1024u

typedef struct {
    int64_t key;
    uint32_t count; // 0 marks an empty slot so all int64_t keys (including 0) are valid.
} freq_entry_t;

typedef struct {
    freq_entry_t* slots;
    size_t cap;
    size_t len;
} freq_map_t;

// Fast 64-bit bit-mixer (MurmurHash3 fmix64 finalizer) to avoid clustering on integer IDs.
static inline size_t hash_key(int64_t key, size_t mask) {
    uint64_t x = (uint64_t)key;
    x ^= x >> 33;
    x *= 0xff51afd7ed558ccdULL;
    x ^= x >> 33;
    return (size_t)x & mask;
}

static void map_rehash(freq_map_t* m, size_t new_cap) {
    freq_entry_t* next = calloc(new_cap, sizeof(freq_entry_t));
    if (!next) abort();

    const size_t mask = new_cap - 1;
    for (size_t i = 0; i < m->cap; ++i) {
        if (m->slots[i].count == 0) continue;
        size_t idx = hash_key(m->slots[i].key, mask);
        while (next[idx].count != 0) idx = (idx + 1) & mask;
        next[idx] = m->slots[i];
    }
    free(m->slots);
    m->slots = next;
    m->cap = new_cap;
}

static void map_add(freq_map_t* m, int64_t key, uint32_t delta) {
    // Start compact (4 KiB) and rehash at 70% load factor.
    if (m->cap == 0) {
        map_rehash(m, 256);
    } else if ((m->len + 1) * 10 >= m->cap * 7) {
        map_rehash(m, m->cap * 2);
    }

    const size_t mask = m->cap - 1;
    size_t idx = hash_key(key, mask);
    while (m->slots[idx].count != 0) {
        if (m->slots[idx].key == key) {
            m->slots[idx].count += delta;
            return;
        }
        idx = (idx + 1) & mask;
    }
    m->slots[idx] = (freq_entry_t){key, delta};
    ++m->len;
}

static bool next_int(const char** p, const char* end, int64_t* out) {
    const char* s = *p;
    while (s < end && isspace((unsigned char)*s)) ++s;
    if (s >= end) return false;

    bool neg = (*s == '-');
    if (neg || *s == '+') ++s;

    uint64_t val = 0;
    while (s < end && (unsigned)(*s - '0') <= 9u) {
        val = val * 10ULL + (uint64_t)(*s - '0');
        ++s;
    }
    *p = s;
    *out = (int64_t)(neg ? (0ULL - val) : val);
    return true;
}

static inline bool outranks(int64_t key, uint32_t count, freq_entry_t cur, bool least_frequent) {
    bool better_freq = least_frequent ? (count < cur.count) : (count > cur.count);
    return better_freq || (count == cur.count && key < cur.key);
}

static void push_top3(freq_entry_t top[3], size_t* len, int64_t key, uint32_t count,
                      bool least_frequent) {
    size_t pos = 0;
    while (pos < *len && !outranks(key, count, top[pos], least_frequent)) {
        ++pos;
    }
    if (pos < 3) {
        size_t next_len = *len < 3 ? *len + 1 : 3;
        for (size_t j = next_len - 1; j > pos; --j) {
            top[j] = top[j - 1];
        }
        top[pos] = (freq_entry_t){key, count};
        *len = next_len;
    }
}

static int64_t solve(const char* input, size_t len, bool least_frequent) {
    uint32_t direct[DIRECT_RANGE] = {0};
    freq_map_t map = {NULL, 0, 0};
    bool spilled = false;

    const char* cursor = input;
    const char* const end = input + len;
    int64_t id = 0;

    // Count ID frequencies on the stack, spilling to the hash map only if out of range.
    while (next_int(&cursor, end, &id)) {
        if (!spilled && id >= 0 && (uint64_t)id < DIRECT_RANGE) {
            ++direct[id];
        } else {
            if (!spilled) {
                for (size_t i = 0; i < DIRECT_RANGE; ++i) {
                    if (direct[i] != 0) map_add(&map, (int64_t)i, direct[i]);
                }
                spilled = true;
            }
            map_add(&map, id, 1);
        }
    }

    freq_entry_t top[3] = {0};
    size_t top_len = 0;
    if (!spilled) {
        for (size_t i = 0; i < DIRECT_RANGE; ++i) {
            if (direct[i] != 0) push_top3(top, &top_len, (int64_t)i, direct[i], least_frequent);
        }
    } else {
        for (size_t i = 0; i < map.cap; ++i) {
            if (map.slots[i].count != 0) {
                push_top3(top, &top_len, map.slots[i].key, map.slots[i].count, least_frequent);
            }
        }
        free(map.slots);
    }

    if (top_len < 3) return 0;
    return top[0].key * top[1].key * top[2].key;
}

static int64_t part1(const char* input, size_t len) {
    return solve(input, len, false);
}

static int64_t part2(const char* input, size_t len) {
    return solve(input, len, true);
}

static int test_edge_cases(void) {
    const char* spill_input = "10\n10\n10\n20\n20\n20\n-5\n-5\n-5\n-5\n1024\n1024\n2000\n-3\n";
    if (part1(spill_input, strlen(spill_input)) != -1000 ||
        part2(spill_input, strlen(spill_input)) != -6144000) {
        fprintf(stderr, "FAIL Day 1 spill/negative edge case\n");
        return 1;
    }
    return 0;
}

int main(int argc, char** argv) {
#ifdef AOC_DAY_DIR
    const char* day_dir = AOC_DAY_DIR;
#else
    const char* day_dir = "..";
#endif
    return aoc_run_day(argc, argv, day_dir, part1, part2, "186276", "193050", test_edge_cases);
}
