use std::cmp::{max, min};
use std::{env, fs};

struct Range {
  min: i64,
  max: i64,
  count: u64,
}

impl Range {
  fn new(min: i64, max: i64, count: u64) -> Self {
    Self { min, max, count }
  }
}

enum Op {
  Add(i64),
  SubtractFrom(i64),
}

enum Condition {
  Always,
  Less(i64),
  Greater(i64),
}

struct Instruction {
  op: Op,
  condition: Condition,
}

fn parse_op(left: &str, right: &str) -> Op {
  if left == "acc" {
    Op::Add(right.parse().unwrap())
  } else {
    Op::SubtractFrom(left.parse().unwrap())
  }
}

fn parse(input: &str) -> Vec<Instruction> {
  let mut instructions = Vec::new();

  for l in input.lines() {
    let parts: Vec<&str> = l.split(' ').collect();

    let instruction = match parts.as_slice() {
      [_, _, p1, _, p2] => Instruction {
        op: parse_op(p1, p2),
        condition: Condition::Always,
      },
      [_, _, p1, _, p2, _, _, "<", y] => Instruction {
        op: parse_op(p1, p2),
        condition: Condition::Less(y.parse().unwrap()),
      },
      [_, _, p1, _, p2, _, _, ">", y] => Instruction {
        op: parse_op(p1, p2),
        condition: Condition::Greater(y.parse().unwrap()),
      },
      _ => unreachable!(),
    };

    instructions.push(instruction);
  }

  instructions
}

fn part1(instructions: &[Instruction], item: i64) -> i64 {
  let mut acc = item;

  for instruction in instructions {
    let run = match instruction.condition {
      Condition::Always => true,
      Condition::Less(y) => acc < y,
      Condition::Greater(y) => acc > y,
    };

    if run {
      acc = match instruction.op {
        Op::Add(x) => acc + x,
        Op::SubtractFrom(x) => x - acc,
      };
    }
  }

  acc
}

fn merge(ranges: &[Range]) -> Vec<Range> {
  let mut cuts: Vec<i64> = Vec::new();
  for r in ranges {
    cuts.push(r.min);
    cuts.push(r.max + 1);
  }

  cuts.sort();
  cuts.dedup();

  let mut merged: Vec<Range> = Vec::new();
  for pair in cuts.windows(2) {
    let start = pair[0];
    let end = pair[1] - 1;
    let count = ranges
      .iter()
      .filter(|r| r.min <= start && start <= r.max)
      .map(|r| r.count)
      .sum();

    if count > 0 {
      merged.push(Range::new(start, end, count));
    }
  }

  merged
}

fn part2(instructions: &[Instruction]) -> u64 {
  let mut ranges: Vec<Range> = vec![Range::new(
    -1_000_000_000_000_000_000,
    1_000_000_000_000_000_000,
    1,
  )];

  for instruction in instructions {
    let mut next: Vec<Range> = Vec::new();

    for r in ranges.iter() {
      let mut new_range = match instruction.condition {
        Condition::Always => Range::new(r.min, r.max, r.count),
        Condition::Less(y) => Range::new(r.min, min(r.max, y - 1), r.count),
        Condition::Greater(y) => Range::new(max(r.min, y + 1), r.max, r.count),
      };

      if new_range.min <= new_range.max {
        match instruction.op {
          Op::Add(x) => {
            new_range.min += x;
            new_range.max += x;
          }
          Op::SubtractFrom(x) => {
            new_range = Range::new(x - new_range.max, x - new_range.min, r.count);
          }
        }
      }

      if new_range.min <= new_range.max {
        next.push(new_range);
      }

      let skipped = match instruction.condition {
        Condition::Always => continue,
        Condition::Less(y) => Range::new(max(r.min, y), r.max, r.count),
        Condition::Greater(y) => Range::new(r.min, min(r.max, y), r.count),
      };

      if skipped.min <= skipped.max {
        next.push(skipped);
      }
    }

    ranges = merge(&next);
  }

  ranges
    .iter()
    .filter(|r| r.min <= 2026 && 2026 <= r.max)
    .map(|r| r.count)
    .sum()
}

fn main() {
  let path = env::args().nth(1).unwrap_or("inputs/day11.txt".into());
  let input = fs::read_to_string(&path).expect(&path);
  let instructions = parse(&input);
  println!("Part 1: {}", part1(&instructions, 2026));
  println!("Part 2: {}", part2(&instructions));
}

#[cfg(test)]
mod tests {
  use super::*;

  const EXAMPLE: &str = "\
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
";

  #[test]
  fn part1_example() {
    assert_eq!(part1(&parse(EXAMPLE), 2026), 3545);
  }

  #[test]
  fn part2_example() {
    assert_eq!(part2(&parse(EXAMPLE)), 40);
  }
}
