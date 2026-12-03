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

fn part1(input: &str) -> i64 {
  let mut steps = 0;
  let mut prev = color_index('r');

  for c in input.chars() {
    let new_color = color_index(c);
    let dist = (new_color - prev + 5).rem_euclid(6) + 1;
    prev = new_color;
    steps += dist;
  }

  steps
}

fn part2(input: &str) -> i64 {
  let mut counts = [0usize; 6];
  for c in input.chars() {
    counts[color_index(c) as usize] += 1;
  }

  let mut new_path = String::new();
  for c in ['r', 'v', 'b', 'g', 'y', 'o'] {
    new_path.extend(std::iter::repeat_n(c, counts[color_index(c) as usize]));
  }

  part1(&new_path)
}

fn main() {
  let path = env::args().nth(1).unwrap_or("inputs/day02.txt".into());
  let input = fs::read_to_string(&path).expect(&path);
  let input = input.trim();

  println!("Part 1: {}", part1(&input));
  println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn part1_example() {
    assert_eq!(part1("roygbv"), 11);
    assert_eq!(part1("vbgyor"), 30);
    assert_eq!(part1("vvvvvv"), 35);
  }

  #[test]
  fn part2_example() {
    assert_eq!(part2("rybryb"), 32);
    assert_eq!(part2("vrvbvg"), 33);
    assert_eq!(part2("groovyyoyo"), 55);
    assert_eq!(part2("roygbvroygbvroygbv"), 103);
  }
}
