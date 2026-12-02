use std::env;
use std::fmt::Display;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// Formats a duration concisely in `ns`, `µs`, `ms`, or `s`.
pub fn format_duration(d: Duration) -> String {
    let nanos = d.as_nanos();
    if nanos < 1_000 {
        format!("{nanos} ns")
    } else if nanos < 1_000_000 {
        format!("{:.2} µs", nanos as f64 / 1_000.0)
    } else if nanos < 1_000_000_000 {
        format!("{:.2} ms", nanos as f64 / 1_000_000.0)
    } else {
        format!("{:.3} s", d.as_secs_f64())
    }
}

/// Standard CLI entrypoint for Rust AoC day binaries.
/// Supports `--sample`, `--input <path>`, and `--part 1|2`.
pub fn run_day<D1, D2, F1, F2>(day_dir: &str, part1: F1, part2: F2)
where
    D1: Display,
    D2: Display,
    F1: FnOnce(&str) -> D1,
    F2: FnOnce(&str) -> D2,
{
    let mut use_sample = false;
    let mut custom_input: Option<PathBuf> = None;
    let mut only_part: Option<u8> = None;

    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--sample" | "-s" => use_sample = true,
            "--input" | "-i" => {
                let p = args.next().expect("--input requires a file path");
                custom_input = Some(PathBuf::from(p));
            }
            "--part" | "-p" => {
                let val = args.next().expect("--part requires 1 or 2");
                let parsed: u8 = val.parse().expect("--part must be 1 or 2");
                assert!(parsed == 1 || parsed == 2, "--part must be 1 or 2");
                only_part = Some(parsed);
            }
            other => {
                custom_input = Some(PathBuf::from(other));
            }
        }
    }

    let filename = if use_sample { "sample.txt" } else { "input.txt" };
    let input_path = custom_input.unwrap_or_else(|| {
        let local = Path::new(filename);
        if local.exists() {
            local.to_path_buf()
        } else {
            Path::new(day_dir).join(filename)
        }
    });

    let input = fs::read_to_string(&input_path).unwrap_or_else(|e| {
        eprintln!("Failed to read input file {}: {e}", input_path.display());
        std::process::exit(1);
    });

    if only_part.is_none_or(|p| p == 1) {
        let t0 = Instant::now();
        let ans = part1(&input);
        let dt = t0.elapsed();
        println!("Part 1: {ans} ({})", format_duration(dt));
    }
    if only_part.is_none_or(|p| p == 2) {
        let t0 = Instant::now();
        let ans = part2(&input);
        let dt = t0.elapsed();
        println!("Part 2: {ans} ({})", format_duration(dt));
    }
}
