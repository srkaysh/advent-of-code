// Advent of Code 2026 Day 02 — Fulminating Farmland
//
// Waypoints cycle through 6 colors: r(0) o(1) y(2) g(3) b(4) v(5), starting at r(0).
// - Part 1: sums cyclic step distances directly in one pass without a lookup matrix.
// - Part 2: counts each color in O(N), then groups identical colors in O(1) (<= 6 steps)
//   since staying on the current color always yields the maximum step distance of 6.

use aoc_utils::run_day;

/// Maps ASCII color bytes to indices 0..=5 and all other bytes (whitespace) to -1.
const COLOR_LUT: [i8; 256] = {
    let mut lut = [-1i8; 256];
    lut[b'r' as usize] = 0;
    lut[b'o' as usize] = 1;
    lut[b'y' as usize] = 2;
    lut[b'g' as usize] = 3;
    lut[b'b' as usize] = 4;
    lut[b'v' as usize] = 5;
    lut
};

fn part1(input: &str) -> i64 {
    let mut cur = 0i64; // Robot starts at red (0).
    let mut total = 0i64;

    for &b in input.as_bytes() {
        let target = i64::from(COLOR_LUT[b as usize]);
        if target < 0 {
            continue;
        }
        let d = target - cur;
        total += if d <= 0 { d + 6 } else { d };
        cur = target;
    }
    total
}

fn part2(input: &str) -> i64 {
    let mut counts = [0i64; 6];
    for &b in input.as_bytes() {
        let color = COLOR_LUT[b as usize];
        if color >= 0 {
            counts[color as usize] += 1;
        }
    }

    // Consume all initial red instructions first (each moves distance 6).
    let mut total = 6 * counts[0];
    counts[0] = 0;
    let mut cur = 0usize;

    // From `cur`, the furthest available distinct color is found scanning backwards (offset 1..6);
    // once reached at distance (6 - offset), all remaining copies of it take distance 6 each.
    while let Some((offset, next)) = (1..6)
        .map(|d| (d, (cur + 6 - d) % 6))
        .find(|&(_, c)| counts[c] > 0)
    {
        total += 6 * counts[next] - offset as i64;
        counts[next] = 0;
        cur = next;
    }
    total
}

fn main() {
    run_day(concat!(env!("CARGO_MANIFEST_DIR"), "/.."), part1, part2);
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = include_str!("../../sample.txt");

    #[test]
    fn test_part1_examples() {
        assert_eq!(part1(SAMPLE), 16);
        assert_eq!(part1("obbvb"), 16);
        assert_eq!(part1("roygbv"), 11);
        assert_eq!(part1("vbgyor"), 30);
        assert_eq!(part1("vvvvvv"), 35);
    }

    #[test]
    fn test_part2_examples() {
        assert_eq!(part2(SAMPLE), 32);
        assert_eq!(part2("vrvbvg"), 33);
        assert_eq!(part2("groovyyoyo"), 55);
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }
}
