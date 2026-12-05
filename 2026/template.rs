//! Day N. Copy to src/bin/dayNN.rs and run with: cargo run --bin dayNN

use std::env;
use std::fs;

fn main() {
    let path = env::args().nth(1).unwrap_or_else(default_input_path);
    let input = fs::read_to_string(&path).unwrap_or_else(|e| panic!("could not read {path}: {e}"));

    let data = parse(&input);
    println!("Part 1: {}", part1(&data));
    println!("Part 2: {}", part2(&data));
}

/// `inputs/<binary name>.txt`, relative to this crate's folder.
fn default_input_path() -> String {
    format!(
        "{}/inputs/{}.txt",
        env!("CARGO_MANIFEST_DIR"),
        env!("CARGO_BIN_NAME")
    )
}

fn parse(input: &str) -> Vec<&str> {
    input.lines().collect()
}

fn part1(data: &[&str]) -> usize {
    data.len()
}

fn part2(_data: &[&str]) -> usize {
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
paste the example from the puzzle here
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE)), 1);
    }
}
