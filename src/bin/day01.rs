use std::{collections::HashMap, env, fs};

fn part1(input: &str) -> u64 {
    let nums: Vec<&str> = input.lines().collect();
    let mut counts: HashMap<&str, u64> = HashMap::new();

    for n in nums {
        *counts.entry(n.trim()).or_insert(0) += 1;
    }

    let mut top_three: [(u64, u64); 3] = [(0, 0); 3];
    for (key, val) in &counts {
        let mut cur = (key.parse::<u64>().expect("Not a valid number"), *val);
        for i in 0..top_three.len() {
            if cur.1 > top_three[i].1 {
                std::mem::swap(&mut top_three[i], &mut cur);
            }
        }
    }

    top_three[0].0 * top_three[1].0 * top_three[2].0
}

fn part2(input: &str) -> u64 {
    let nums: Vec<&str> = input.lines().collect();
    let mut counts: HashMap<&str, u64> = HashMap::new();

    for n in nums {
        *counts.entry(n.trim()).or_insert(0) += 1;
    }

    let mut top_three: [(u64, u64); 3] = [(0, 10000000); 3];
    for (key, val) in &counts {
        let mut cur = (key.parse::<u64>().expect("Not a valid number"), *val);
        for i in 0..top_three.len() {
            if cur.1 < top_three[i].1 {
                std::mem::swap(&mut top_three[i], &mut cur);
            }
        }
    }

    top_three[0].0 * top_three[1].0 * top_three[2].0
}

fn main() {
    let path = env::args().nth(1).unwrap_or("inputs/day01.txt".into());
    let input = fs::read_to_string(&path).expect(&path);
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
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
    76";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 186276);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 193050);
    }
}
