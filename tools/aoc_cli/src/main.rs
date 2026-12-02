mod aoc_http;
mod common;
mod runner;
mod scaffold;

use crate::aoc_http::{FetchOutcome, fetch_input, fetch_question};
use crate::common::{Lang, find_workspace_root, parse_lang_list, validate_year_day};
use std::env;
use std::path::PathBuf;
use std::process;

fn print_help() {
    println!(
        "\
Advent of Code CLI (pure Rust, zero Python)

USAGE:
  ./aoc <command> [options]

COMMANDS:
  new <year> <day> [--lang rust|cpp|c|all] [--no-fetch]
      Scaffold a puzzle day directory, register Cargo/CMake targets, and auto-fetch input.txt & question.md if .env is set.
      `--lang` accepts comma-separated values (e.g., `--lang rust,cpp`) or `all`. Defaults to `rust`.

  fetch <year> <day> [--force] [--input-only | --question-only]
      Download and cache puzzle input (input.txt) and puzzle description (question.md) (requires .env).

  test <year> <day> [--lang rust|cpp|c|all]
      Run Rust `cargo test` and/or C/C++ `--test` builds under ASan+UBSan.

  run <year> <day> [--lang rust|cpp|c|all] [--sample] [--input <path>] [--part 1|2] [--debug]
      Build and run solution(s) against input.txt (or sample.txt).

  bench <year> <day> [--lang rust|cpp|c|all] [--iters <N>] [--sample]
      Benchmark release builds side by side across implemented languages.

  submit <year> <day> <part> [answer] [--lang rust|cpp|c] [--yes]
      Submit answer (or auto-run release solution to extract answer) to adventofcode.com.

  status [year]
      List scaffolded days, available inputs, and languages.

  sync
      Configure CMake debug/release build trees and refresh compile_commands.json.

  self-test
      Run unit tests for Rust (aoc_utils, aoc_cli) and C/C++ (cpp_utils_test, c_utils_test)."
    );
}

fn parse_u16(s: &str, name: &str) -> Result<u16, String> {
    s.parse::<u16>()
        .map_err(|_| format!("Invalid {name}: '{s}'"))
}

fn parse_u8(s: &str, name: &str) -> Result<u8, String> {
    s.parse::<u8>()
        .map_err(|_| format!("Invalid {name}: '{s}'"))
}

fn require_arg<'a>(args: &'a [String], idx: usize, name: &str) -> Result<&'a str, String> {
    args.get(idx)
        .map(String::as_str)
        .ok_or_else(|| format!("Missing required argument <{name}>. Run `./aoc help`."))
}

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() || matches!(args[0].as_str(), "help" | "-h" | "--help") {
        print_help();
        return Ok(());
    }

    let root = find_workspace_root()?;
    let cmd = args[0].as_str();
    let rest = &args[1..];

    match cmd {
        "new" => {
            let year = parse_u16(require_arg(rest, 0, "year")?, "year")?;
            let day = parse_u8(require_arg(rest, 1, "day")?, "day")?;
            validate_year_day(year, day)?;

            let mut langs = vec![Lang::Rust];
            let mut auto_fetch = true;
            let mut i = 2;
            while i < rest.len() {
                match rest[i].as_str() {
                    "--lang" | "-l" => {
                        i += 1;
                        let val = require_arg(rest, i, "lang")?;
                        langs = parse_lang_list(val)?;
                    }
                    "--no-fetch" => auto_fetch = false,
                    other => return Err(format!("Unknown option for `new`: {other}")),
                }
                i += 1;
            }
            scaffold::create_day(&root, year, day, &langs, auto_fetch)
        }
        "fetch" => {
            let year = parse_u16(require_arg(rest, 0, "year")?, "year")?;
            let day = parse_u8(require_arg(rest, 1, "day")?, "day")?;
            validate_year_day(year, day)?;
            let mut force = false;
            let mut want_input = true;
            let mut want_question = true;
            for arg in &rest[2..] {
                match arg.as_str() {
                    "--force" | "-f" => force = true,
                    "--input-only" => {
                        want_input = true;
                        want_question = false;
                    }
                    "--question-only" => {
                        want_input = false;
                        want_question = true;
                    }
                    other => return Err(format!("Unknown option for `fetch`: {other}")),
                }
            }
            if want_input {
                match fetch_input(&root, year, day, force)? {
                    FetchOutcome::Downloaded => println!("Downloaded {year}/day{day:02}/input.txt"),
                    FetchOutcome::Cached => {
                        println!("Already cached: {year}/day{day:02}/input.txt (use --force to re-fetch)")
                    }
                }
            }
            if want_question {
                match fetch_question(&root, year, day, force)? {
                    FetchOutcome::Downloaded => {
                        println!("Downloaded {year}/day{day:02}/question.md")
                    }
                    FetchOutcome::Cached => {
                        println!("Already cached: {year}/day{day:02}/question.md (use --force to re-fetch)")
                    }
                }
            }
            Ok(())
        }
        "test" => {
            let year = parse_u16(require_arg(rest, 0, "year")?, "year")?;
            let day = parse_u8(require_arg(rest, 1, "day")?, "day")?;
            validate_year_day(year, day)?;
            let mut langs = None;
            let mut i = 2;
            while i < rest.len() {
                match rest[i].as_str() {
                    "--lang" | "-l" => {
                        i += 1;
                        langs = Some(parse_lang_list(require_arg(rest, i, "lang")?)?);
                    }
                    other => return Err(format!("Unknown option for `test`: {other}")),
                }
                i += 1;
            }
            runner::test_day(&root, year, day, langs)
        }
        "run" => {
            let year = parse_u16(require_arg(rest, 0, "year")?, "year")?;
            let day = parse_u8(require_arg(rest, 1, "day")?, "day")?;
            validate_year_day(year, day)?;
            let mut langs = None;
            let mut sample = false;
            let mut input: Option<PathBuf> = None;
            let mut part = None;
            let mut debug = false;

            let mut i = 2;
            while i < rest.len() {
                match rest[i].as_str() {
                    "--lang" | "-l" => {
                        i += 1;
                        langs = Some(parse_lang_list(require_arg(rest, i, "lang")?)?);
                    }
                    "--sample" | "-s" => sample = true,
                    "--debug" | "-d" => debug = true,
                    "--input" | "-i" => {
                        i += 1;
                        input = Some(PathBuf::from(require_arg(rest, i, "path")?));
                    }
                    "--part" | "-p" => {
                        i += 1;
                        let p = parse_u8(require_arg(rest, i, "part")?, "part")?;
                        if p != 1 && p != 2 {
                            return Err("--part must be 1 or 2".to_string());
                        }
                        part = Some(p);
                    }
                    other => return Err(format!("Unknown option for `run`: {other}")),
                }
                i += 1;
            }
            runner::run_day(&root, year, day, langs, sample, input.as_deref(), part, debug)
        }
        "bench" => {
            let year = parse_u16(require_arg(rest, 0, "year")?, "year")?;
            let day = parse_u8(require_arg(rest, 1, "day")?, "day")?;
            validate_year_day(year, day)?;
            let mut langs = None;
            let mut iters: usize = 5;
            let mut sample = false;
            let mut i = 2;
            while i < rest.len() {
                match rest[i].as_str() {
                    "--lang" | "-l" => {
                        i += 1;
                        langs = Some(parse_lang_list(require_arg(rest, i, "lang")?)?);
                    }
                    "--iters" | "-n" => {
                        i += 1;
                        let raw = require_arg(rest, i, "iters")?;
                        iters = raw
                            .parse()
                            .map_err(|_| format!("Invalid iteration count: {raw}"))?;
                    }
                    "--sample" | "-s" => sample = true,
                    other => return Err(format!("Unknown option for `bench`: {other}")),
                }
                i += 1;
            }
            runner::bench_day(&root, year, day, langs, iters, sample)
        }
        "submit" => {
            let year = parse_u16(require_arg(rest, 0, "year")?, "year")?;
            let day = parse_u8(require_arg(rest, 1, "day")?, "day")?;
            let part = parse_u8(require_arg(rest, 2, "part")?, "part")?;
            validate_year_day(year, day)?;
            let mut answer: Option<String> = None;
            let mut langs = None;
            let mut auto_yes = false;

            let mut i = 3;
            while i < rest.len() {
                match rest[i].as_str() {
                    "--lang" | "-l" => {
                        i += 1;
                        langs = Some(parse_lang_list(require_arg(rest, i, "lang")?)?);
                    }
                    "--yes" | "-y" => auto_yes = true,
                    val if !val.starts_with('-') && answer.is_none() => {
                        answer = Some(val.to_string());
                    }
                    other => return Err(format!("Unknown argument for `submit`: {other}")),
                }
                i += 1;
            }
            runner::submit_day(&root, year, day, part, answer.as_deref(), langs, auto_yes)
        }
        "status" => {
            let year = match rest.first() {
                Some(y) => Some(parse_u16(y, "year")?),
                None => None,
            };
            runner::status_days(&root, year)
        }
        "sync" => runner::sync_cmake(&root, true),
        "self-test" => runner::self_test(&root),
        other => Err(format!("Unknown command '{other}'. Run `./aoc help`.")),
    }
}

fn main() {
    if let Err(err) = run() {
        eprintln!("error: {err}");
        process::exit(1);
    }
}
