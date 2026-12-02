use crate::aoc_http::{FetchOutcome, fetch_input, fetch_question};
use crate::common::{Lang, day_dir};
use crate::runner::sync_cmake;
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

const RUST_CARGO_TMPL: &str = include_str!("../../templates/rust_Cargo.toml.tmpl");
const RUST_MAIN_TMPL: &str = include_str!("../../templates/rust_main.rs.tmpl");
const CPP_MAIN_TMPL: &str = include_str!("../../templates/cpp_main.cpp.tmpl");
const C_MAIN_TMPL: &str = include_str!("../../templates/c_main.c.tmpl");

fn render_template(tmpl: &str, year: u16, day: u8) -> String {
    let day_pad = format!("{day:02}");
    let crate_name = format!("aoc_{year}_day{day_pad}");
    tmpl.replace("{{YEAR}}", &year.to_string())
        .replace("{{DAY}}", &day.to_string())
        .replace("{{DAY_PAD}}", &day_pad)
        .replace("{{CRATE_NAME}}", &crate_name)
}

pub fn update_cargo_members(cargo_toml: &str, new_member: &str) -> Result<String, String> {
    let members_idx = cargo_toml
        .find("members = [")
        .ok_or_else(|| "Could not find `members = [` in root Cargo.toml".to_string())?;
    let bracket_start = members_idx + "members = [".len();
    let bracket_end_rel = cargo_toml[bracket_start..]
        .find(']')
        .ok_or_else(|| "Unclosed `members = [` array in root Cargo.toml".to_string())?;
    let bracket_end = bracket_start + bracket_end_rel;

    let inner = &cargo_toml[bracket_start..bracket_end];
    let mut members = BTreeSet::new();
    for line in inner.lines() {
        let trimmed = line.trim().trim_end_matches(',').trim();
        if trimmed.starts_with('"') && trimmed.ends_with('"') && trimmed.len() >= 2 {
            members.insert(trimmed[1..trimmed.len() - 1].to_string());
        }
    }
    members.insert(new_member.to_string());

    // Keep shared libraries & tools first, then chronological YYYY/dayXX crates.
    let mut core = Vec::new();
    let mut days = Vec::new();
    for m in members {
        if m.starts_with("libs/") || m.starts_with("tools/") {
            core.push(m);
        } else {
            days.push(m);
        }
    }
    core.extend(days);

    let mut rebuilt = String::from("\n");
    for m in core {
        rebuilt.push_str(&format!("    \"{m}\",\n"));
    }

    let mut out = String::with_capacity(cargo_toml.len() + new_member.len() + 16);
    out.push_str(&cargo_toml[..bracket_start]);
    out.push_str(&rebuilt);
    out.push_str(&cargo_toml[bracket_end..]);
    Ok(out)
}

fn write_if_missing(path: &Path, content: &str) -> Result<bool, String> {
    if path.exists() {
        return Ok(false);
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Failed creating {}: {e}", parent.display()))?;
    }
    fs::write(path, content).map_err(|e| format!("Failed writing {}: {e}", path.display()))?;
    Ok(true)
}

pub fn create_day(
    root: &Path,
    year: u16,
    day: u8,
    langs: &[Lang],
    auto_fetch: bool,
) -> Result<(), String> {
    let dir = day_dir(root, year, day);
    fs::create_dir_all(&dir).map_err(|e| format!("Failed creating {}: {e}", dir.display()))?;

    let sample_path = dir.join("sample.txt");
    if write_if_missing(&sample_path, "")? {
        println!("Created {}", sample_path.strip_prefix(root).unwrap_or(&sample_path).display());
    }

    let mut touched_rust = false;
    let mut touched_cmake = false;

    for &lang in langs {
        match lang {
            Lang::Rust => {
                let cargo_path = dir.join("rust/Cargo.toml");
                let main_path = dir.join("rust/src/main.rs");
                if write_if_missing(&cargo_path, &render_template(RUST_CARGO_TMPL, year, day))? {
                    println!("Created {}", cargo_path.strip_prefix(root).unwrap_or(&cargo_path).display());
                }
                if write_if_missing(&main_path, &render_template(RUST_MAIN_TMPL, year, day))? {
                    println!("Created {}", main_path.strip_prefix(root).unwrap_or(&main_path).display());
                }
                touched_rust = true;
            }
            Lang::Cpp => {
                let main_path = dir.join("cpp/main.cpp");
                if write_if_missing(&main_path, &render_template(CPP_MAIN_TMPL, year, day))? {
                    println!("Created {}", main_path.strip_prefix(root).unwrap_or(&main_path).display());
                }
                touched_cmake = true;
            }
            Lang::C => {
                let main_path = dir.join("c/main.c");
                if write_if_missing(&main_path, &render_template(C_MAIN_TMPL, year, day))? {
                    println!("Created {}", main_path.strip_prefix(root).unwrap_or(&main_path).display());
                }
                touched_cmake = true;
            }
        }
    }

    if touched_rust {
        let root_cargo = root.join("Cargo.toml");
        let existing = fs::read_to_string(&root_cargo)
            .map_err(|e| format!("Failed reading root Cargo.toml: {e}"))?;
        let member_rel = format!("{year}/day{day:02}/rust");
        let updated = update_cargo_members(&existing, &member_rel)?;
        if updated != existing {
            fs::write(&root_cargo, updated)
                .map_err(|e| format!("Failed updating root Cargo.toml: {e}"))?;
            println!("Registered {member_rel} in Cargo.toml");
        }
    }

    if touched_cmake {
        sync_cmake(root, false)?;
    }

    if auto_fetch {
        match fetch_input(root, year, day, false) {
            Ok(FetchOutcome::Downloaded) => println!("Downloaded {year}/day{day:02}/input.txt"),
            Ok(FetchOutcome::Cached) => println!("Using cached {year}/day{day:02}/input.txt"),
            Err(err) => eprintln!("[note] Skipped input auto-fetch: {err}"),
        }
        match fetch_question(root, year, day, false) {
            Ok(FetchOutcome::Downloaded) => println!("Downloaded {year}/day{day:02}/question.md"),
            Ok(FetchOutcome::Cached) => println!("Using cached {year}/day{day:02}/question.md"),
            Err(err) => eprintln!("[note] Skipped question auto-fetch: {err}"),
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn updates_cargo_members_idempotently() {
        let orig = "[workspace]\nresolver = \"2\"\nmembers = [\n    \"libs/rust/aoc_utils\",\n    \"tools/aoc_cli\",\n]\n";
        let once = update_cargo_members(orig, "2026/day01/rust").unwrap();
        assert!(once.contains("    \"2026/day01/rust\",\n"));
        let twice = update_cargo_members(&once, "2026/day01/rust").unwrap();
        assert_eq!(once, twice);
    }
}
