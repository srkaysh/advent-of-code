use std::env;
use std::fmt;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Lang {
    Rust,
    Cpp,
    C,
}

impl Lang {
    pub const ALL: [Self; 3] = [Self::Rust, Self::Cpp, Self::C];

    pub const fn dir_name(self) -> &'static str {
        match self {
            Self::Rust => "rust",
            Self::Cpp => "cpp",
            Self::C => "c",
        }
    }

    pub fn from_str(s: &str) -> Result<Self, String> {
        match s.trim().to_ascii_lowercase().as_str() {
            "rust" | "rs" => Ok(Self::Rust),
            "cpp" | "c++" | "cxx" => Ok(Self::Cpp),
            "c" => Ok(Self::C),
            other => Err(format!(
                "Unknown language '{other}'. Expected rust, cpp, c, or all."
            )),
        }
    }
}

impl fmt::Display for Lang {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.dir_name())
    }
}

pub fn parse_lang_list(spec: &str) -> Result<Vec<Lang>, String> {
    let trimmed = spec.trim();
    if trimmed.eq_ignore_ascii_case("all") {
        return Ok(Lang::ALL.to_vec());
    }
    let mut langs = Vec::new();
    for item in trimmed.split(',') {
        let lang = Lang::from_str(item)?;
        if !langs.contains(&lang) {
            langs.push(lang);
        }
    }
    if langs.is_empty() {
        return Err("No languages specified.".to_string());
    }
    Ok(langs)
}

pub fn find_workspace_root() -> Result<PathBuf, String> {
    let mut dir = env::current_dir().map_err(|e| format!("Cannot read current dir: {e}"))?;
    loop {
        if dir.join("Cargo.toml").is_file() && dir.join("libs/rust/aoc_utils").is_dir() {
            return Ok(dir);
        }
        if !dir.pop() {
            break;
        }
    }
    Err("Could not locate advent-of-code workspace root.".to_string())
}

pub fn day_dir(root: &Path, year: u16, day: u8) -> PathBuf {
    root.join(format!("{year}")).join(format!("day{day:02}"))
}

pub fn validate_year_day(year: u16, day: u8) -> Result<(), String> {
    if !(2015..=2100).contains(&year) {
        return Err(format!("Year {year} out of supported range (2015..=2100)."));
    }
    if !(1..=25).contains(&day) {
        return Err(format!("Day {day} out of range (1..=25)."));
    }
    Ok(())
}

pub fn detect_langs(day_path: &Path) -> Vec<Lang> {
    Lang::ALL
        .into_iter()
        .filter(|l| match l {
            Lang::Rust => day_path.join("rust/Cargo.toml").is_file(),
            Lang::Cpp => day_path.join("cpp/main.cpp").is_file(),
            Lang::C => day_path.join("c/main.c").is_file(),
        })
        .collect()
}
