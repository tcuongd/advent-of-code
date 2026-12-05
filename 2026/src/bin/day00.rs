//! Worked example: 2022 Day 1 (Calorie Counting), ported from ../2022/day1.py.
//!
//! The input is groups of numbers separated by blank lines. Part 1 is the
//! largest group total; part 2 is the sum of the three largest totals.
//!
//! Run with: cargo run --bin day00

use std::env;
use std::fs;

fn main() {
    // Use the path given on the command line, or fall back to inputs/day00.txt.
    let path = env::args().nth(1).unwrap_or_else(default_input_path);
    let input = fs::read_to_string(&path).unwrap_or_else(|e| panic!("could not read {path}: {e}"));

    let elves = parse(&input);
    println!("Part 1: {}", part1(&elves));
    println!("Part 2: {}", part2(&elves));
}

/// `inputs/<binary name>.txt`, relative to this crate's folder so `cargo run`
/// works from any directory. `env!` reads these at compile time.
fn default_input_path() -> String {
    format!(
        "{}/inputs/{}.txt",
        env!("CARGO_MANIFEST_DIR"),
        env!("CARGO_BIN_NAME")
    )
}

fn parse(input: &str) -> Vec<Vec<u64>> {
    input
        .trim()
        .split("\n\n")
        .map(|group| {
            group
                .lines()
                .map(|line| line.parse().expect("not a number"))
                .collect()
        })
        .collect()
}

fn totals(elves: &[Vec<u64>]) -> Vec<u64> {
    elves.iter().map(|elf| elf.iter().sum()).collect()
}

fn part1(elves: &[Vec<u64>]) -> u64 {
    totals(elves).into_iter().max().unwrap()
}

fn part2(elves: &[Vec<u64>]) -> u64 {
    let mut totals = totals(elves);
    totals.sort_unstable_by(|a, b| b.cmp(a));
    totals.iter().take(3).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
1000
2000
3000

4000

5000
6000

7000
8000
9000

10000
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE)), 24000);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse(EXAMPLE)), 45000);
    }
}
