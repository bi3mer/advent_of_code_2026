use std::{env, fs};

fn part1(input: &str) -> u64 {
  let mut squares = 0;
  let map: Vec<&[u8]> = input.lines().map(|l| l.as_bytes()).collect();

  let h = map.len();
  let w = map[0].len();

  for y in 0..h {
    for x in 0..w {
      if map[y][x] != b'#' {
        continue;
      }

      let mut d = 1; // square width and height
      while x + d < w && y + d < h {
        squares +=
          (map[y][x + d] == b'#' && map[y + d][x] == b'#' && map[y + d][x + d] == b'#') as u64;
        d += 1;
      }
    }
  }

  squares
}

fn part2(input: &str) -> u64 {
  let mut squares = 0;
  let map: Vec<&[u8]> = input.lines().map(|l| l.as_bytes()).collect();

  let h = map.len();
  let w = map[0].len();

  for y in 0..h {
    for x in 0..w {
      for d in 1..w.min(h) {
        if x + d < w && y + d < h {
          let mut dx = d;
          let mut dy = 0;

          while dx > 0 {
            squares += (map[y][x + dy] == b'#'
              && map[y + dy][x + d] == b'#'
              && map[y + d][x + d - dy] == b'#'
              && map[y + d - dy][x] == b'#') as u64;

            dx -= 1;
            dy += 1;
          }
        }
      }
    }
  }

  squares
}

fn main() {
  let path = env::args().nth(1).unwrap_or("inputs/day03.txt".into());
  let input = fs::read_to_string(&path).expect(&path);
  println!("Part 1: {}", part1(&input));
  println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn part1_one_square() {
    assert_eq!(part1("#...#\n.....\n.....\n.....\n#...#"), 1);
    assert_eq!(part1(".#..#\n.....\n.....\n.#..#\n....."), 1);
    assert_eq!(part1(".....\n.....\n.##..\n.##..\n....."), 1);
    assert_eq!(part1("#.###\n.##.#\n##.##\n.#.#.\n.##.#"), 1);
  }

  #[test]
  fn part1_two_squares() {
    assert_eq!(part1("#..#\n.##.\n.##.\n#..#"), 2);
    assert_eq!(part1("#...#\n.....\n..#.#\n.....\n#.#.#"), 2);
    assert_eq!(
      part1("#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#"),
      2
    );
    assert_eq!(part1(".##..\n.##.#\n.....\n#.##.\n..##."), 2);
  }

  #[test]
  fn part1_five_squares() {
    assert_eq!(part1("#.#.#\n.....\n#.#.#\n.....\n#.#.#"), 5);
  }

  #[test]
  fn part1_thirty_squares() {
    assert_eq!(part1("#####\n#####\n#####\n#####\n#####"), 30);
  }

  #[test]
  fn part2_one_square() {
    assert_eq!(part2("#...#\n.....\n.....\n.....\n#...#"), 1);
    assert_eq!(part2(".#...\n....#\n.....\n#....\n...#."), 1);
    assert_eq!(part2("..#..\n.....\n#...#\n.....\n..#.."), 1);
    assert_eq!(
      part2("....#..\n.......\n#......\n.......\n......#\n.......\n..#...."),
      1
    );
  }

  #[test]
  fn part2_six_squares() {
    assert_eq!(
      part2("#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#"),
      6
    );
    assert_eq!(
      part2("..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#.."),
      6
    );
  }

  #[test]
  fn part2_five_squares() {
    assert_eq!(part2("#.###\n.##.#\n##.##\n.#.#.\n.##.#"), 5);
  }

  #[test]
  fn part2_196_squares() {
    assert_eq!(
      part2("#######\n#######\n#######\n#######\n#######\n#######\n#######"),
      196
    );
  }
}
