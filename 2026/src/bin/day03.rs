//! Day 3

use std::collections::HashSet;
use std::env;
use std::fs;

// (x, y) is (x=0, y=0) top-left (like an image)
#[derive(Debug, Clone)]
struct Forest {
    points: HashSet<(usize, usize)>,
    width: usize,
    height: usize,
}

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

fn parse(input: &str) -> Forest {
    let lines: Vec<&str> = input.lines().collect();
    let height: usize = lines.len();
    let width: usize = lines.first().map_or(0, |l| l.len());

    let points: HashSet<(usize, usize)> = lines
        .iter()
        .enumerate()
        .flat_map(|(y, line)| {
            line.chars()
                .enumerate()
                .filter(|(_, c)| *c == '#')
                .map(move |(x, _)| (x, y))
        })
        .collect();

    Forest {
        points,
        width,
        height,
    }
}

fn part1(data: &Forest) -> usize {
    // Test each point as the top-left, for all side lengths <= min(width - x - 1, height - y - 1)
    // i.e. at (0, 0), for width = 4, height = 5, the side lengths can be 1 (x = 1), 2 (x = 2), 3 (x = 3).
    let mut squares: usize = 0;

    for &(x, y) in data.points.iter() {
        let max_len = (data.width - x - 1).min(data.height - y - 1);
        for l in 1..=max_len {
            let checks = [(x + l, y), (x, y + l), (x + l, y + l)];
            if checks.iter().all(|p| data.points.contains(p)) {
                squares += 1;
            }
        }
    }

    squares
}

fn part2(data: &Forest) -> usize {
    // Test each point as the top-left, for all side lengths <= min(width - x - 1, height - y - 1)
    // i.e. at (0, 0), for width = 4, height = 5, the side lengths can be 1 (x = 1), 2 (x = 2), 3 (x = 3).
    let mut squares: usize = 0;

    for &(x, y) in data.points.iter() {
        let len_max = (data.width - x - 1).min(data.height - y - 1);
        for l in 1..=len_max {
            // Non-rotated checks. tr, br, bl
            let tr = (x + l, y);
            let br = (x + l, y + l);
            let bl = (x, y + l);
            let checks = [(x + l, y), (x + l, y + l), (x, y + l)];
            if checks.iter().all(|p| data.points.contains(p)) {
                squares += 1;
            }

            // For rotated checks, translate the candidate corners by d: tr down, br down-left, bl left.
            // Max translate is determined by: the left-most candidate, the bottom-most coordinate
            let translate_max = bl.0.min(data.height - br.1 - 1);
            for d in 1..=translate_max {
                let rchecks = [(tr.0, tr.1 + d), (br.0 - d, br.1 + d), (bl.0 - d, bl.1)];
                if rchecks.iter().all(|p| data.points.contains(p)) {
                    squares += 1;
                }
            }
        }
    }

    squares
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_1: &str = "\
#...#
.....
.....
.....
#...#
";

    const EXAMPLE_2: &str = "\
.#..#
.....
.....
.#..#
.....
";

    const EXAMPLE_3: &str = "\
.....
.....
.##..
.##..
.....
";

    const EXAMPLE_4: &str = "\
#.###
.##.#
##.##
.#.#.
.##.#
";

    const EXAMPLE_5: &str = "\
#..#
.##.
.##.
#..#
";

    const EXAMPLE_6: &str = "\
#...#
.....
..#.#
.....
#.#.#
";

    const EXAMPLE_7: &str = "\
#...#..
.......
..#...#
.......
#...#..
.......
..#...#
";

    const EXAMPLE_8: &str = "\
.##..
.##.#
.....
#.##.
..##.
";

    const EXAMPLE_9: &str = "\
#.#.#
.....
#.#.#
.....
#.#.#
";

    const EXAMPLE_10: &str = "\
#####
#####
#####
#####
#####
";

    const EXAMPLE_11: &str = "\
#...#
.....
.....
.....
#...#
";

    const EXAMPLE_12: &str = "\
.#...
....#
.....
#....
...#.
";

    const EXAMPLE_13: &str = "\
..#..
.....
#...#
.....
..#..
";

    const EXAMPLE_14: &str = "\
....#..
.......
#......
.......
......#
.......
..#....
";

    const EXAMPLE_15: &str = "\
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
";

    const EXAMPLE_16: &str = "\
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
";

    const EXAMPLE_17: &str = "\
#.###
.##.#
##.##
.#.#.
.##.#
";

    const EXAMPLE_18: &str = "\
#######
#######
#######
#######
#######
#######
#######
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE_1)), 1);
        assert_eq!(part1(&parse(EXAMPLE_2)), 1);
        assert_eq!(part1(&parse(EXAMPLE_3)), 1);
        assert_eq!(part1(&parse(EXAMPLE_4)), 1);
        assert_eq!(part1(&parse(EXAMPLE_5)), 2);
        assert_eq!(part1(&parse(EXAMPLE_6)), 2);
        assert_eq!(part1(&parse(EXAMPLE_7)), 2);
        assert_eq!(part1(&parse(EXAMPLE_8)), 2);
        assert_eq!(part1(&parse(EXAMPLE_9)), 5);
        assert_eq!(part1(&parse(EXAMPLE_10)), 30);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse(EXAMPLE_11)), 1);
        assert_eq!(part2(&parse(EXAMPLE_12)), 1);
        assert_eq!(part2(&parse(EXAMPLE_13)), 1);
        assert_eq!(part2(&parse(EXAMPLE_14)), 1);
        assert_eq!(part2(&parse(EXAMPLE_15)), 6);
        assert_eq!(part2(&parse(EXAMPLE_16)), 6);
        assert_eq!(part2(&parse(EXAMPLE_17)), 5);
        assert_eq!(part2(&parse(EXAMPLE_18)), 196);
    }
}
