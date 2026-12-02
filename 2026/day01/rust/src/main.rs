// Advent of Code 2026 Day 01 — Dusty Shed
//
// Finds the product of the 3 most frequent (Part 1) or 3 least frequent (Part 2) IDs.
// Uses a 4 KiB stack table for IDs in [0, 1024) (zero heap allocations on small IDs)
// and spills to a fast FxHash map only when an out-of-range ID appears.

use aoc_utils::run_day;
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};

const DIRECT_RANGE: usize = 1024;

/// Minimal multiplicative hasher (avoids SipHash overhead for integer keys).
#[derive(Default)]
struct FxHasher(u64);

impl Hasher for FxHasher {
    #[inline]
    fn write_i64(&mut self, i: i64) {
        self.0 = (self.0 ^ i as u64).wrapping_mul(0x517c_c1b7_2722_0a95);
    }

    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.0 = (self.0 ^ u64::from(b)).wrapping_mul(0x517c_c1b7_2722_0a95);
        }
    }

    #[inline]
    fn finish(&self) -> u64 {
        self.0
    }
}

type FreqMap = HashMap<i64, u32, BuildHasherDefault<FxHasher>>;

/// Parses the next whitespace-delimited signed integer from `bytes` starting at `*pos`.
#[inline]
fn next_int(bytes: &[u8], pos: &mut usize) -> Option<i64> {
    let mut i = *pos;
    while i < bytes.len() && bytes[i].is_ascii_whitespace() {
        i += 1;
    }
    if i >= bytes.len() {
        return None;
    }

    let neg = bytes[i] == b'-';
    if neg || bytes[i] == b'+' {
        i += 1;
    }

    let mut val = 0u64;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        val = val.wrapping_mul(10).wrapping_add(u64::from(bytes[i] - b'0'));
        i += 1;
    }
    *pos = i;
    Some((if neg { val.wrapping_neg() } else { val }) as i64)
}

#[cold]
#[inline(never)]
fn spill_to_map(direct: &[u32; DIRECT_RANGE]) -> FreqMap {
    let mut map = FreqMap::with_capacity_and_hasher(256, Default::default());
    for (id, &freq) in direct.iter().enumerate() {
        if freq != 0 {
            map.insert(id as i64, freq);
        }
    }
    map
}

/// Returns true if candidate `(id, freq)` outranks `cur`, breaking ties by smaller ID.
#[inline]
fn outranks(id: i64, freq: u32, cur: (i64, u32), least_frequent: bool) -> bool {
    let better_freq = if least_frequent {
        freq < cur.1
    } else {
        freq > cur.1
    };
    better_freq || (freq == cur.1 && id < cur.0)
}

/// Inserts `(id, freq)` into the sorted top-3 array.
#[inline]
fn push_top3(
    top: &mut [(i64, u32); 3],
    len: &mut usize,
    id: i64,
    freq: u32,
    least_frequent: bool,
) {
    let mut pos = 0;
    while pos < *len && !outranks(id, freq, top[pos], least_frequent) {
        pos += 1;
    }
    if pos < 3 {
        let next_len = (*len + 1).min(3);
        for j in (pos + 1..next_len).rev() {
            top[j] = top[j - 1];
        }
        top[pos] = (id, freq);
        *len = next_len;
    }
}

fn solve(input: &str, least_frequent: bool) -> i64 {
    let bytes = input.as_bytes();
    let mut direct = [0u32; DIRECT_RANGE];
    let mut map: Option<FreqMap> = None;
    let mut cursor = 0;

    // Count frequencies directly on the stack, spilling to a hash map only if needed.
    while let Some(id) = next_int(bytes, &mut cursor) {
        if let Some(m) = &mut map {
            *m.entry(id).or_insert(0) += 1;
        } else if id >= 0 && (id as usize) < DIRECT_RANGE {
            direct[id as usize] += 1;
        } else {
            let mut m = spill_to_map(&direct);
            *m.entry(id).or_insert(0) += 1;
            map = Some(m);
        }
    }

    // Select the 3 highest-priority distinct IDs in one pass.
    let mut top = [(0i64, 0u32); 3];
    let mut len = 0usize;
    match map {
        None => {
            for (id, &freq) in direct.iter().enumerate() {
                if freq != 0 {
                    push_top3(&mut top, &mut len, id as i64, freq, least_frequent);
                }
            }
        }
        Some(m) => {
            for (id, freq) in m {
                push_top3(&mut top, &mut len, id, freq, least_frequent);
            }
        }
    }

    if len < 3 {
        return 0;
    }
    top[0].0 * top[1].0 * top[2].0
}

fn part1(input: &str) -> i64 {
    solve(input, false)
}

fn part2(input: &str) -> i64 {
    solve(input, true)
}

fn main() {
    run_day(concat!(env!("CARGO_MANIFEST_DIR"), "/.."), part1, part2);
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = include_str!("../../sample.txt");

    #[test]
    fn test_part1_sample() {
        assert_eq!(part1(SAMPLE), 186276);
    }

    #[test]
    fn test_part2_sample() {
        assert_eq!(part2(SAMPLE), 193050);
    }

    #[test]
    fn test_spill_negatives_and_ties() {
        let input = "10\n10\n10\n20\n20\n20\n-5\n-5\n-5\n-5\n1024\n1024\n2000\n-3\n";
        assert_eq!(part1(input), -1000);
        assert_eq!(part2(input), -6_144_000);
        assert_eq!(part1("5\n5\n7\n"), 0);
    }
}
