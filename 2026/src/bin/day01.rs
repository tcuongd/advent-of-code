// Elves searching for the contraptions, gizmos, and apparatuses

use std::cmp::Reverse;
use std::collections::HashMap;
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

fn parse(input: &str) -> Vec<u32> {
    input.lines().map(|s| s.parse().unwrap()).collect()
}

fn part1(data: &[u32]) -> u64 {
    let mut counts: HashMap<u32, u32> = HashMap::new();
    for id in data {
        *counts.entry(*id).or_insert(0) += 1;
    }
    let mut paired: Vec<(u32, u32)> = counts.into_iter().collect();
    paired.sort_by_key(|&(_, count)| Reverse(count));

    paired
        .iter()
        .take(3)
        .map(|&(id, _)| u64::from(id))
        .product()
}

fn part2(data: &[u32]) -> u64 {
    let mut counts: HashMap<u32, u32> = HashMap::new();
    for id in data {
        *counts.entry(*id).or_insert(0) += 1;
    }
    let mut paired: Vec<(u32, u32)> = counts.into_iter().collect();
    paired.sort_by_key(|&(_, count)| count);

    paired
        .iter()
        .take(3)
        .map(|&(id, _)| u64::from(id))
        .product()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE)), 186276);
    }
}
