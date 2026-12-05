# Advent of Code 2026 (Rust)

## Toolchain

Rust is installed through `rustup` (from the nix profile). It manages the
compiler and tools:

- `rustc`: the compiler. You rarely call it directly.
- `cargo`: build tool and package manager. Use this for everything.
- `clippy` (`cargo clippy`): linter. Its suggestions are a good way to pick up idiomatic Rust.
- `rustfmt` (`cargo fmt`): formatter.

```sh
rustup update stable                  # update to the latest stable Rust
rustup component add rust-analyzer    # language server for editor support (optional)
rustup doc --std                      # open the standard library docs offline
```

## Project layout

This folder is a single Cargo package (`aoc2026`). Each day is a separate
binary in `src/bin/`:

```
2026/
├── Cargo.toml          # package manifest: name, edition, dependencies
├── Cargo.lock          # exact dependency versions (commit this)
├── template.rs         # starting point for a new day
├── inputs/             # puzzle inputs, e.g. inputs/day01.txt (gitignored)
├── src/bin/
│   ├── day00.rs        # worked example (2022 day 1 ported from Python)
│   └── day01.rs        # ...
└── target/             # build output (gitignored)
```

Cargo turns every file in `src/bin/` into its own executable, named after the
file. No registration is needed.

### How this project was created

```sh
mkdir 2026 && cd 2026
cargo init --name aoc2026   # a package name can't start with a digit, so --name is needed
```

This creates `Cargo.toml` and `src/main.rs`. Here, `src/main.rs` was replaced
with `src/bin/` so that each day gets its own binary. Use `cargo new <name>` to
create a project in a new directory instead.

### Starting a new day

```sh
cp template.rs src/bin/day01.rs
# save your puzzle input to inputs/day01.txt
cargo run --bin day01
```

The template reads `inputs/<binary name>.txt` by default, so you don't need to
edit the path.

## Compiling and running

Run these from inside `2026/`:

```sh
cargo run --bin day01                  # compile (if changed) and run
cargo run --bin day01 -- example.txt   # pass args to your program after `--`
cargo run --release --bin day01        # optimised build, much faster for heavy puzzles
cargo build                            # compile only; binaries go in target/debug/
cargo check                            # type-check without building (fastest feedback)
cargo test --bin day01                 # run the #[test] functions in day01.rs
cargo test                             # run tests for every day
cargo clippy                           # lint
cargo fmt                              # format all files
```

The default build is a debug build: it compiles quickly but runs slowly, and it
panics on integer overflow. If a solution takes too long, try `--release` before
changing the algorithm. Release builds wrap on overflow silently, so test in
debug first.

## Reading and parsing the input

Puzzle inputs are plain text. Read the whole file into a `String`:

```rust
let input = std::fs::read_to_string("inputs/day01.txt").expect("missing input");
```

Then parse it with `str` methods. Most of these return **iterators**, which are
lazy. Call `.collect()` to build a `Vec` (or another collection) from one.

### Common patterns

One number per line:

```rust
let nums: Vec<i64> = input.lines().map(|l| l.parse().unwrap()).collect();
```

Several numbers per line, separated by whitespace:

```rust
let rows: Vec<Vec<i64>> = input
    .lines()
    .map(|l| l.split_whitespace().map(|n| n.parse().unwrap()).collect())
    .collect();
```

Delimited fields such as `3-7,10-12` or `name: value`:

```rust
let (left, right) = line.split_once(',').unwrap();      // "3-7", "10-12"
let (a, b) = left.split_once('-').unwrap();             // "3", "7"
let a: u32 = a.parse().unwrap();

let parts: Vec<&str> = line.split(", ").collect();      // split on every match
let n: u32 = line.trim_start_matches("Game ").parse().unwrap();
```

Blocks separated by blank lines:

```rust
for block in input.trim().split("\n\n") {
    for line in block.lines() { /* ... */ }
}
```

2D character grid:

```rust
let grid: Vec<Vec<char>> = input.lines().map(|l| l.chars().collect()).collect();
let (rows, cols) = (grid.len(), grid[0].len());
let c = grid[r][c_idx];

// When the input is ASCII, bytes are cheaper than chars:
let grid: Vec<&[u8]> = input.lines().map(str::as_bytes).collect();
if grid[r][c] == b'#' { /* ... */ }
```

Single digit characters:

```rust
let digits: Vec<u32> = line.chars().map(|c| c.to_digit(10).unwrap()).collect();
```

### Notes

- **Type annotations.** `parse()` needs to know which type to produce. Either
  annotate the variable (`let n: u64 = s.parse().unwrap()`) or use the
  "turbofish" form (`s.parse::<u64>()`).
- **`&str` vs `String`.** `&str` borrows text that lives somewhere else;
  `String` owns its text. `split` and `lines` return `&str` slices pointing into
  `input`, so `input` has to stay alive while you use them. If you need owned
  copies, use `.to_string()`.
- **`unwrap()` / `expect("msg")`.** These extract the value from an `Option` or
  `Result` and crash if it isn't there. That's acceptable here because the
  input is trusted. In other Rust code you'd use `?` or `match` instead.
- **Trailing newline.** Input files end with `\n`. `lines()` handles this, but
  `split('\n')` produces a trailing empty string. Call `.trim()` first if
  needed.
- **Integer sizes.** AoC answers often exceed `i32`. Use `i64` or `u64` by
  default, and `usize` for indexing into a `Vec`.

### Testing against the example

Each puzzle includes a small example with a known answer. Put it in a test
(see `day00.rs`):

```rust
#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
1000
2000
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE)), 3000);
    }
}
```

The `\` after the opening quote skips the first newline, so the example starts
at the beginning of the string. Run it with `cargo test --bin day01`. You can
also save the example to a file and run `cargo run --bin day01 -- inputs/day01_example.txt`.

## Adding dependencies

Libraries are called **crates** and come from [crates.io](https://crates.io).
Add one with:

```sh
cargo add itertools
cargo add regex
cargo add rayon        # parallel iterators
```

This adds a line under `[dependencies]` in `Cargo.toml`, such as
`itertools = "0.14"`. The next build downloads and compiles the crate, and
`Cargo.lock` records the exact version. Remove one with `cargo rm <crate>`.

Then use it in code:

```rust
use itertools::Itertools;

let pairs = nums.iter().tuple_combinations::<(_, _)>();
let joined = words.iter().join(",");
```

Crate docs are at `https://docs.rs/<crate>`. `cargo doc --open` builds
documentation for your dependencies locally.

Crates that are useful for AoC:

| Crate | For |
| --- | --- |
| `itertools` | `tuple_combinations`, `permutations`, `sorted`, `counts`, `join`, ... |
| `regex` | pulling numbers or fields out of irregular lines |
| `rustc-hash` | `FxHashMap`/`FxHashSet`, faster than the std hasher |
| `pathfinding` | ready-made BFS, Dijkstra, A* |
| `rayon` | `.par_iter()` to brute-force across CPU cores |

The standard library already covers a lot: `HashMap`, `HashSet`, `BTreeMap`,
`VecDeque` (for BFS), and `BinaryHeap` (for Dijkstra) are all in
`std::collections`.

## Producing the answer

Print each part's answer to stdout and paste it into the website:

```rust
println!("Part 1: {}", part1(&data));
println!("Part 2: {answer}");      // variables can go inside the braces
eprintln!("debug: {data:?}");      // stderr; {:?} prints debug output for Vec, tuples, etc.
```

`{:?}` works for any type that has `#[derive(Debug)]`, and `{:#?}`
pretty-prints it. Use `dbg!(expr)` to print a value along with its file and
line number, then return the value, so it can be dropped into the middle of an
expression.
