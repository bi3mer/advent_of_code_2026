use std::{env, fs};

#[derive(Debug, PartialEq)]
struct Params<'a> {
  seed: &'a str,
  start: usize,
  length: usize,
}

fn parse(input: &str) -> Params<'_> {
  let lines: Vec<&str> = input.lines().collect();

  Params {
    seed: &lines[0][6..],
    start: lines[1][16..].parse().unwrap(),
    length: lines[2][17..].parse().unwrap(),
  }
}

fn part1(params: &Params) -> String {
  let l = params.start + params.length;
  let mut p: String = params.seed.to_owned();
  let mut i = 0;

  while p.len() < l {
    p.push_str(&p[i..(i + i + 1)].chars().rev().collect::<String>());
    i += 1;
  }

  p[(params.start - 1)..(l - 1)].to_string()
}

fn part2(params: &Params) -> String {
  let seed_length = params.seed.len();
  let mut p: String = String::new();

  for i in 0..params.length {
    let mut pos = 100000000000000 + params.start + i - 1;
    while pos >= seed_length {
      // n(n-1)/2 is the number of characters add before step n then add
      // seed_length since that is the correct block size.
      //
      // seed_length + n(n-1)/2 <= pos
      // n^2 - n <= 2(pos - seed_length)
      // n^2 - n - 2(pos - seed_length) <= 0
      //
      // quadratic: ax^2 + bx + c = 0
      // x = (-b +- sqrt(b^2 - 4ac)) / 2a
      //
      // Goes to:
      //
      // n = (1 +- sqrt(1^2 - 4(1)(-2(pos - seed_length)))) / 2(1)
      let n = (1 + (1 + 8 * (pos - seed_length)).isqrt()) / 2;

      // n(n-1)/2 is how many letters steps 1 to n-1 added, so block n starts
      // at seed_length + n(n-1)/2. Subtracting that start from pos gives the
      // index within the block.
      let k = pos - (seed_length + n * (n - 1) / 2);

      // move pos back to the index this letter was copied from
      pos = 2 * n - 2 - k;
    }

    p.push(params.seed.as_bytes()[pos] as char);
  }

  p
}

fn main() {
  let path = env::args().nth(1).unwrap_or("inputs/day08.txt".into());
  let input = fs::read_to_string(&path).expect(&path);
  let params = parse(&input);

  println!("Part 1: {}", part1(&params));
  println!("Part 2: {}", part2(&params));
}

#[cfg(test)]
mod tests {
  use super::*;

  const EXAMPLE: Params = Params {
    seed: "abcde",
    start: 60,
    length: 8,
  };

  #[test]
  fn parse_example() {
    let input = "\
Seed: abcde
Password start: 60
Password length: 8
";
    assert_eq!(parse(input), EXAMPLE);
  }

  #[test]
  fn part1_example() {
    assert_eq!(part1(&EXAMPLE), "dceacbed");
  }

  #[test]
  fn part2_example() {
    assert_eq!(part2(&EXAMPLE), "edebcaac");
  }
}
