use crate::aoc_http::{SubmitOutcome, fetch_question, submit_answer};
use crate::common::{Lang, day_dir, detect_langs};
use std::fs;
use std::io::{self, Write};
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

fn run_status_cmd(cmd: &mut Command, label: &str) -> Result<(), String> {
    let status = cmd
        .status()
        .map_err(|e| format!("Failed launching {label}: {e}"))?;
    if !status.success() {
        return Err(format!("{label} exited with status {status}"));
    }
    Ok(())
}

fn run_capture_cmd(cmd: &mut Command, label: &str) -> Result<String, String> {
    let out = cmd
        .output()
        .map_err(|e| format!("Failed launching {label}: {e}"))?;
    if !out.status.success() {
        let stdout = String::from_utf8_lossy(&out.stdout);
        let stderr = String::from_utf8_lossy(&out.stderr);
        return Err(format!(
            "{label} failed ({}):\n{}{}",
            out.status, stdout, stderr
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

pub fn sync_cmake(root: &Path, also_release: bool) -> Result<(), String> {
    let debug_dir = root.join("build/debug");
    let mut cfg_debug = Command::new("cmake");
    cfg_debug
        .arg("-S")
        .arg(root)
        .arg("-B")
        .arg(&debug_dir)
        .args(["-G", "Ninja", "-DCMAKE_BUILD_TYPE=Debug"]);
    run_status_cmd(&mut cfg_debug, "cmake (debug)")?;

    let cc_src = debug_dir.join("compile_commands.json");
    let cc_link = root.join("compile_commands.json");
    if cc_src.is_file() {
        let _ = fs::remove_file(&cc_link);
        symlink("build/debug/compile_commands.json", &cc_link)
            .map_err(|e| format!("Failed symlinking compile_commands.json: {e}"))?;
    }

    if also_release {
        let release_dir = root.join("build/release");
        let mut cfg_rel = Command::new("cmake");
        cfg_rel
            .arg("-S")
            .arg(root)
            .arg("-B")
            .arg(&release_dir)
            .args(["-G", "Ninja", "-DCMAKE_BUILD_TYPE=Release"]);
        run_status_cmd(&mut cfg_rel, "cmake (release)")?;
    }
    Ok(())
}

fn ensure_cmake_dir(root: &Path, debug: bool) -> Result<PathBuf, String> {
    let build_dir = root.join(if debug { "build/debug" } else { "build/release" });
    if !build_dir.join("build.ninja").is_file() {
        let mut cfg = Command::new("cmake");
        cfg.arg("-S").arg(root).arg("-B").arg(&build_dir).args([
            "-G",
            "Ninja",
            if debug {
                "-DCMAKE_BUILD_TYPE=Debug"
            } else {
                "-DCMAKE_BUILD_TYPE=Release"
            },
        ]);
        run_status_cmd(&mut cfg, "cmake configure")?;
        if debug {
            let cc_link = root.join("compile_commands.json");
            let _ = fs::remove_file(&cc_link);
            let _ = symlink("build/debug/compile_commands.json", &cc_link);
        }
    }
    Ok(build_dir)
}

fn cmake_target_name(year: u16, day: u8, lang: Lang) -> String {
    format!("aoc_{year}_day{day:02}_{}", lang.dir_name())
}

fn build_target(root: &Path, year: u16, day: u8, lang: Lang, debug: bool) -> Result<PathBuf, String> {
    match lang {
        Lang::Rust => {
            let pkg = format!("aoc_{year}_day{day:02}");
            let mut cmd = Command::new("cargo");
            cmd.current_dir(root).args(["build", "-p", &pkg]);
            if !debug {
                cmd.arg("--release");
            }
            run_status_cmd(&mut cmd, &format!("cargo build {pkg}"))?;
            Ok(root
                .join("target")
                .join(if debug { "debug" } else { "release" })
                .join(pkg))
        }
        Lang::Cpp | Lang::C => {
            let build_dir = ensure_cmake_dir(root, debug)?;
            let target = cmake_target_name(year, day, lang);
            let mut cmd = Command::new("cmake");
            cmd.arg("--build").arg(&build_dir).args(["--target", &target]);
            run_status_cmd(&mut cmd, &format!("cmake --build {target}"))?;
            Ok(build_dir.join(target))
        }
    }
}

fn resolve_target_langs(root: &Path, year: u16, day: u8, requested: Option<Vec<Lang>>) -> Result<Vec<Lang>, String> {
    let dir = day_dir(root, year, day);
    if !dir.is_dir() {
        return Err(format!(
            "Day directory {year}/day{day:02} does not exist. Run `./aoc new {year} {day}` first."
        ));
    }
    let available = detect_langs(&dir);
    if available.is_empty() {
        return Err(format!(
            "No Rust, C++, or C solutions found in {year}/day{day:02}."
        ));
    }
    match requested {
        Some(req) => {
            for l in &req {
                if !available.contains(l) {
                    return Err(format!(
                        "Language '{l}' is not scaffolded in {year}/day{day:02} (available: {}).",
                        available
                            .iter()
                            .map(ToString::to_string)
                            .collect::<Vec<_>>()
                            .join(", ")
                    ));
                }
            }
            Ok(req)
        }
        None => Ok(available),
    }
}

pub fn test_day(root: &Path, year: u16, day: u8, requested: Option<Vec<Lang>>) -> Result<(), String> {
    let langs = resolve_target_langs(root, year, day, requested)?;
    for lang in langs {
        println!("=== Testing {year}/day{day:02} [{lang}] ===");
        match lang {
            Lang::Rust => {
                let pkg = format!("aoc_{year}_day{day:02}");
                let mut cmd = Command::new("cargo");
                cmd.current_dir(root).args(["test", "-p", &pkg]);
                run_status_cmd(&mut cmd, &format!("cargo test {pkg}"))?;
            }
            Lang::Cpp | Lang::C => {
                let bin = build_target(root, year, day, lang, true)?;
                let mut cmd = Command::new(&bin);
                cmd.current_dir(root).arg("--test");
                run_status_cmd(&mut cmd, &format!("{lang} --test"))?;
            }
        }
    }
    Ok(())
}

pub fn run_day(
    root: &Path,
    year: u16,
    day: u8,
    requested: Option<Vec<Lang>>,
    sample: bool,
    input: Option<&Path>,
    part: Option<u8>,
    debug: bool,
) -> Result<(), String> {
    let langs = resolve_target_langs(root, year, day, requested)?;
    for lang in langs {
        println!("=== Running {year}/day{day:02} [{lang}] ===");
        let bin = build_target(root, year, day, lang, debug)?;
        let mut cmd = Command::new(&bin);
        cmd.current_dir(root);
        if sample {
            cmd.arg("--sample");
        }
        if let Some(p) = input {
            cmd.arg("--input").arg(p);
        }
        if let Some(pt) = part {
            cmd.arg("--part").arg(pt.to_string());
        }
        run_status_cmd(&mut cmd, &format!("run {year}/day{day:02} [{lang}]"))?;
    }
    Ok(())
}

fn format_secs(d: Duration) -> String {
    let ns = d.as_nanos();
    if ns < 1_000 {
        format!("{ns} ns")
    } else if ns < 1_000_000 {
        format!("{:.2} µs", ns as f64 / 1e3)
    } else if ns < 1_000_000_000 {
        format!("{:.2} ms", ns as f64 / 1e6)
    } else {
        format!("{:.3} s", d.as_secs_f64())
    }
}

pub fn bench_day(
    root: &Path,
    year: u16,
    day: u8,
    requested: Option<Vec<Lang>>,
    iters: usize,
    sample: bool,
) -> Result<(), String> {
    let langs = resolve_target_langs(root, year, day, requested)?;
    let iters = iters.max(1);

    struct BenchRow {
        lang: Lang,
        min: Duration,
        median: Duration,
        mean: Duration,
        last_output: String,
    }

    let mut rows = Vec::new();
    for lang in langs {
        let bin = build_target(root, year, day, lang, false)?;
        let mut times = Vec::with_capacity(iters);
        let mut last_output = String::new();
        for _ in 0..iters {
            let mut cmd = Command::new(&bin);
            cmd.current_dir(root);
            if sample {
                cmd.arg("--sample");
            }
            let t0 = Instant::now();
            last_output = run_capture_cmd(&mut cmd, &format!("bench {lang}"))?;
            times.push(t0.elapsed());
        }
        times.sort();
        let min = times[0];
        let median = times[times.len() / 2];
        let total: Duration = times.iter().copied().sum();
        let mean = total / (times.len() as u32);
        rows.push(BenchRow {
            lang,
            min,
            median,
            mean,
            last_output,
        });
    }

    println!(
        "\nBenchmark {year}/day{day:02} ({iters} release runs, {}):",
        if sample { "sample.txt" } else { "input.txt" }
    );
    println!("{:<8} {:<12} {:<12} {:<12}", "Lang", "Min", "Median", "Mean");
    println!("{}", "-".repeat(46));
    for r in &rows {
        println!(
            "{:<8} {:<12} {:<12} {:<12}",
            r.lang.dir_name(),
            format_secs(r.min),
            format_secs(r.median),
            format_secs(r.mean)
        );
    }
    println!();
    for r in &rows {
        println!("[{}] {}", r.lang, r.last_output.trim());
    }
    Ok(())
}

pub fn parse_part_answer(output: &str, part: u8) -> Option<String> {
    let prefix = format!("Part {part}:");
    for line in output.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix(&prefix) {
            let rest = rest.trim();
            if let Some(idx) = rest.rfind(" (") {
                return Some(rest[..idx].trim().to_string());
            }
            return Some(rest.to_string());
        }
    }
    None
}

pub fn submit_day(
    root: &Path,
    year: u16,
    day: u8,
    part: u8,
    explicit_answer: Option<&str>,
    requested: Option<Vec<Lang>>,
    auto_yes: bool,
) -> Result<(), String> {
    if part != 1 && part != 2 {
        return Err("Part must be 1 or 2.".to_string());
    }

    let answer = match explicit_answer {
        Some(ans) => ans.trim().to_string(),
        None => {
            let langs = resolve_target_langs(root, year, day, requested)?;
            let lang = if langs.len() == 1 {
                langs[0]
            } else {
                return Err(format!(
                    "Multiple languages exist for {year}/day{day:02}; specify `--lang` when auto-extracting answer."
                ));
            };
            let bin = build_target(root, year, day, lang, false)?;
            let mut cmd = Command::new(&bin);
            cmd.current_dir(root).args(["--part", &part.to_string()]);
            let out = run_capture_cmd(&mut cmd, &format!("run {year}/day{day:02} [{lang}]"))?;
            parse_part_answer(&out, part).ok_or_else(|| {
                format!("Could not parse `Part {part}: <answer>` from output:\n{out}")
            })?
        }
    };

    if !auto_yes {
        print!("Submit `{answer}` for {year} Day {day:02} Part {part}? [y/N]: ");
        io::stdout().flush().map_err(|e| e.to_string())?;
        let mut resp = String::new();
        io::stdin().read_line(&mut resp).map_err(|e| e.to_string())?;
        if !matches!(resp.trim().to_ascii_lowercase().as_str(), "y" | "yes") {
            println!("Submission cancelled.");
            return Ok(());
        }
    }

    let outcome = submit_answer(root, year, day, part, &answer)?;
    if part == 1 && outcome == SubmitOutcome::Correct {
        match fetch_question(root, year, day, true) {
            Ok(_) => println!("Updated {year}/day{day:02}/question.md with Part 2."),
            Err(err) => eprintln!("[note] Could not refresh question.md with Part 2: {err}"),
        }
    }
    Ok(())
}

pub fn status_days(root: &Path, filter_year: Option<u16>) -> Result<(), String> {
    let mut years = Vec::new();
    let entries = fs::read_dir(root).map_err(|e| e.to_string())?;
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.len() == 4
            && name.chars().all(|c| c.is_ascii_digit())
            && entry.path().is_dir()
            && let Ok(y) = name.parse::<u16>()
            && filter_year.is_none_or(|fy| fy == y)
        {
            years.push(y);
        }
    }
    years.sort();

    if years.is_empty() {
        println!("No puzzle days scaffolded yet. Try `./aoc new 2026 1 --lang rust,cpp`.");
        return Ok(());
    }

    println!(
        "{:<6} {:<7} {:<8} {:<10} {:<8} {}",
        "Year", "Day", "Input", "Question", "Sample", "Languages"
    );
    println!("{}", "-".repeat(58));

    for year in years {
        let ydir = root.join(year.to_string());
        let mut days = Vec::new();
        for entry in fs::read_dir(&ydir).map_err(|e| e.to_string())?.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if let Some(num) = name.strip_prefix("day")
                && let Ok(d) = num.parse::<u8>()
                && entry.path().is_dir()
            {
                days.push(d);
            }
        }
        days.sort();
        for day in days {
            let ddir = day_dir(root, year, day);
            let has_input = ddir
                .join("input.txt")
                .metadata()
                .is_ok_and(|m| m.len() > 0);
            let has_question = ddir
                .join("question.md")
                .metadata()
                .is_ok_and(|m| m.len() > 0);
            let has_sample = ddir.join("sample.txt").is_file();
            let langs = detect_langs(&ddir)
                .into_iter()
                .map(|l| l.dir_name())
                .collect::<Vec<_>>()
                .join(", ");
            println!(
                "{:<6} day{:<4} {:<8} {:<10} {:<8} {}",
                year,
                format!("{day:02}"),
                if has_input { "yes" } else { "-" },
                if has_question { "yes" } else { "-" },
                if has_sample { "yes" } else { "-" },
                if langs.is_empty() { "-" } else { &langs }
            );
        }
    }
    Ok(())
}

pub fn self_test(root: &Path) -> Result<(), String> {
    println!("=== Running Rust workspace unit tests (aoc_utils & aoc_cli) ===");
    let mut cargo = Command::new("cargo");
    cargo
        .current_dir(root)
        .args(["test", "-p", "aoc_utils", "-p", "aoc_cli"]);
    run_status_cmd(&mut cargo, "cargo test")?;

    println!("\n=== Building & running C/C++ library tests (Debug ASan+UBSan) ===");
    sync_cmake(root, false)?;
    let debug_dir = root.join("build/debug");
    let mut build = Command::new("cmake");
    build
        .arg("--build")
        .arg(&debug_dir)
        .args(["--target", "cpp_utils_test", "c_utils_test"]);
    run_status_cmd(&mut build, "cmake --build tests")?;

    let mut ctest = Command::new("ctest");
    ctest
        .arg("--test-dir")
        .arg(&debug_dir)
        .arg("--output-on-failure");
    run_status_cmd(&mut ctest, "ctest")?;

    println!("\nAll self-tests passed.");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_runner_output_answers() {
        let out = "Part 1: 12345 (18.40 µs)\nPart 2: hello world (1.20 ms)\n";
        assert_eq!(parse_part_answer(out, 1).as_deref(), Some("12345"));
        assert_eq!(parse_part_answer(out, 2).as_deref(), Some("hello world"));
        assert_eq!(parse_part_answer(out, 3), None);
    }
}
