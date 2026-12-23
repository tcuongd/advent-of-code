//! Day 2

use std::collections::HashMap;
use std::env;
use std::fs;

// b"..." is a byte string, * copies it into an array.
const COLORS: [u8; 6] = *b"roygbv";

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

fn parse(input: &str) -> Vec<usize> {
    input
        .trim()
        .bytes()
        .map(|c| COLORS.iter().position(|&x| x == c).unwrap())
        .collect()
}

fn distance_from(start: usize, end: usize) -> usize {
    if end > start {
        return end - start;
    } else if end < start {
        return (6 - start) + end;
    } else {
        return 6;
    }
}

fn part1(data: &[usize]) -> usize {
    let mut dist: usize = 0;
    let mut curr: usize = 0;
    for next in data.iter() {
        dist += distance_from(curr, *next);
        curr = *next;
    }

    dist
}

fn part2(data: &[usize]) -> usize {
    let mut counts: HashMap<usize, usize> = HashMap::new();
    for id in data.iter() {
        let key = counts.entry(*id).or_insert(0);
        *key += 1;
    }

    let mut dist: usize = 0;

    let mut curr: usize = 0;
    while !counts.is_empty() {
        let mut best: usize = 0;
        let mut best_dist: usize = 0;
        for (k, _) in counts.iter() {
            if distance_from(curr, *k) > best_dist {
                best_dist = distance_from(curr, *k);
                best = *k;
            }
        }
        // Move once to best, then (N - 1) full loops back to best
        dist += best_dist + 6 * (counts.remove(&best).unwrap() - 1);
        curr = best;
    }

    dist
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse("obbvb")), 16);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse("roygbvroygbvroygbv")), 103);
    }
}
