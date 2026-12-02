# Advent of Code (Rust, C++, & C)

A zero-Python, multi-year Advent of Code workspace supporting **Rust** (Edition 2024), **C++23**, and **C17** side by side with shared utility libraries, automated input caching, sanitized test runs, and release benchmarking.

## One-Time Setup

1. **Configure Advent of Code credentials** (required only for `fetch` / `submit`):
   ```sh
   cp .env.example .env
   ```
   Edit `.env` and fill in:
   - `AOC_SESSION`: Log in to `https://adventofcode.com`, open browser DevTools -> Application/Storage -> Cookies -> copy the `session` cookie value.
   - `AOC_USER_AGENT`: A contact identifier per [AoC automation rules](https://www.reddit.com/r/adventofcode/wiki/faqs/automation/), e.g. `github.com/yourname/advent-of-code by you@example.com`.

   > `.env`, `**/input.txt`, and `**/question.md` are `.gitignore`d so secrets, puzzle inputs, and puzzle statements are never committed.

2. **Verify your toolchain & shared libraries**:
   ```sh
   ./aoc self-test
   ```

## Daily Workflow

### 1. Scaffold a new day
```sh
./aoc new 2026 1 --lang rust        # Rust only (default)
./aoc new 2026 1 --lang cpp         # C++23 only
./aoc new 2026 1 --lang c           # C17 only
./aoc new 2026 1 --lang rust,cpp    # Multiple languages sharing sample.txt & input.txt
./aoc new 2026 1 --lang all         # Rust + C++ + C
```
`new` creates `YYYY/dayXX/sample.txt`, scaffolds the chosen language(s), registers Cargo/CMake targets (and updates `compile_commands.json` for `clangd`), and automatically downloads `input.txt` and `question.md` if `.env` is configured and the puzzle is unlocked.

### 2. Fetch puzzle input & question manually
```sh
./aoc fetch 2026 1                 # Fetch input.txt & question.md (skips cached files)
./aoc fetch 2026 1 --force         # Re-download both (e.g. refresh question.md for Part 2)
./aoc fetch 2026 1 --question-only --force
```

### 3. Test against sample cases
Paste the puzzle's sample input into `YYYY/dayXX/sample.txt`, set the expected sample answer in your solution file, and run:
```sh
./aoc test 2026 1
./aoc test 2026 1 --lang cpp
```
- **Rust**: runs `cargo test -p aoc_2026_day01`
- **C++ / C**: builds in `build/debug` with `-fsanitize=address,undefined` and runs `--test`

### 4. Run & benchmark on real input
```sh
./aoc run 2026 1                    # Release run across implemented languages
./aoc run 2026 1 --sample           # Run against sample.txt without assertions
./aoc run 2026 1 --lang rust --part 1
./aoc run 2026 1 --lang cpp --debug # Debug build with ASan + UBSan
./aoc bench 2026 1 --iters 10       # Side-by-side release benchmark
```

### 5. Submit an answer
```sh
./aoc submit 2026 1 1               # Runs release solution, prompts, then submits Part 1
./aoc submit 2026 1 1 4242 --yes    # Submits explicit answer without prompt
```
When Part 1 is accepted, `submit` automatically refreshes `YYYY/dayXX/question.md` to include Part 2.

### 6. Check progress / sync IDE
```sh
./aoc status                        # Table of all years/days, inputs, and languages
./aoc status 2026                   # Filter to 2026
./aoc sync                          # Refresh CMake build/debug, build/release, and compile_commands.json
```

## Shared Libraries
- **Rust (`aoc_utils`, `libs/rust/aoc_utils`)**: `Grid`, `Point`, `Dir4`, `bfs_distances`, `bfs_shortest_path`, `dijkstra`, `UnionFind`, `gcd`, `lcm`, `ext_gcd`, `mod_inv`, `mod_pow`, `crt`, `shoelace_area2`, `interior_lattice_points`, `extract_ints`, `lines`, `blocks`, `run_day`.
- **C++23 (`aoc/aoc.hpp`, `libs/cpp/include/aoc`)**: `aoc::Grid`, `aoc::Vec2`, `aoc::Dir4`, `aoc::bfs_distances`, `aoc::bfs_shortest_path`, `aoc::dijkstra`, `aoc::DisjointSet`, `aoc::gcd`, `aoc::lcm`, `aoc::mod_inv`, `aoc::mod_pow`, `aoc::crt`, `aoc::shoelace_area2`, `aoc::extract_ints`, `aoc::lines`, `aoc::blocks`, `aoc::run_day`.
- **C17 (`aoc/aoc_c.h`, `libs/cpp/include/aoc/aoc_c.h`)**: `aoc_read_file`, `aoc_now_ns`, `aoc_print_i64`, `aoc_print_str`, `aoc_gcd`, `aoc_lcm`, `aoc_resolve_args`, `AOC_DIRS4`, `AOC_DIRS8`.
