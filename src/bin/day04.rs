use std::{env, fs};

fn fits(code: &[u8], p: usize) -> bool {
  let mut pattern = vec![b'?'; p];

  for i in 0..code.len() {
    let c = code[i];
    let slot = i % p;

    if c == b'?' {
      continue; // any color works here
    }

    if pattern[slot] == b'?' {
      pattern[slot] = c; // fill in ? pattern with required color
    } else if pattern[slot] != c {
      return false;
    }
  }

  true
}

fn part1(input: &str) -> usize {
  let mut total = 0;
  for l in input.lines() {
    for p in 1..=l.len() {
      if fits(l.as_bytes(), p) {
        total += p;
        break;
      }
    }
  }

  total
}

fn part2(input: &str) -> usize {
  let binding = input.replace("\n", "");
  let input = binding.as_bytes();

  for p in 1..=input.len() {
    if fits(input, p) {
      return p;
    }
  }

  input.len()
}

fn main() {
  let path = env::args().nth(1).unwrap_or("inputs/day04.txt".into());
  let input = fs::read_to_string(&path).expect(&path);
  println!("Part 1: {}", part1(&input));
  println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
  use super::*;

  const EXAMPLE: &str = "\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
";

  const EXAMPLE_2: &str = "\
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
";

  #[test]
  fn part1_rgbrgbrgbr() {
    assert_eq!(part1("rgbrgbrgbr"), 3);
  }

  #[test]
  fn part1_qrv() {
    assert_eq!(part1("?rv"), 2);
  }

  #[test]
  fn part1_oqqvqqqy() {
    assert_eq!(part1("o??v???y"), 5);
  }

  #[test]
  fn part1_qqbgqvqq() {
    assert_eq!(part1("??bg?v??"), 4);
  }

  #[test]
  fn part1_qqbqqqqq() {
    assert_eq!(part1("??b?????"), 1);
  }

  #[test]
  fn part1_qqq() {
    assert_eq!(part1("???"), 1);
  }

  #[test]
  fn part1_example() {
    assert_eq!(part1(EXAMPLE), 16);
  }

  #[test]
  fn part2_example() {
    assert_eq!(part2(EXAMPLE_2), 16);
  }

  #[test]
  fn part2_joined() {
    assert_eq!(
      part2("rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r"),
      16
    );
  }
}
