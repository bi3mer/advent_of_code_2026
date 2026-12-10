use std::{env, fs};

fn part1(input: &str) -> u64 {
    let _ = input;
    0
}

fn part2(input: &str) -> u64 {
    let _ = input;
    0
}

fn main() {
    let path = env::args().nth(1).unwrap_or("inputs/day10.txt".into());
    let input = fs::read_to_string(&path).expect(&path);
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
";

    #[test]
    fn part1_region1() {
        let region = EXAMPLE.split("\n\n").nth(0).unwrap();
        assert_eq!(part1(region), 28);
    }

    #[test]
    fn part1_region2() {
        let region = EXAMPLE.split("\n\n").nth(1).unwrap();
        assert_eq!(part1(region), 36);
    }

    #[test]
    fn part1_region3() {
        let region = EXAMPLE.split("\n\n").nth(2).unwrap();
        assert_eq!(part1(region), 48);
    }

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 48384);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 0);
    }
}
