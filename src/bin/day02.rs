use std::{env, fs};

fn color_index(c: char) -> i64 {
  match c {
    'r' => 0,
    'o' => 1,
    'y' => 2,
    'g' => 3,
    'b' => 4,
    'v' => 5,
    _ => panic!("Unknown color: {c}"),
  }
}

fn part1(input: &str) -> u64 {
  let mut chars = input.chars();
  let mut steps = 1;

  while steps < input.len() {}

  (steps + 1) as u64
}

fn part2(input: &str) -> u64 {
  let _ = input;
  0
}

fn main() {
  let path = env::args().nth(1).unwrap_or("inputs/day02.txt".into());
  let input = fs::read_to_string(&path).expect(&path);
  println!("Part 1: {}", part1(&input));
  println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn part1_example() {
    // assert_eq!(part1(EXAMPLE), 16);
    assert_eq!(part1("roygbv"), 11);
    assert_eq!(part1("vbgyor"), 30);
    assert_eq!(part1("vvvvvv"), 35);
  }

  #[test]
  fn part2_example() {
    assert_eq!(part2(EXAMPLE), 0);
  }
}
