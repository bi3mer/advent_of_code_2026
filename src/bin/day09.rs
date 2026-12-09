use std::{env, fs};

// # is an obstruction; no traces can pass through this tile.
// . is a damaged trace. A trace clearly was supposed to be here, but you can't tell what shape it needs to be.
// | is a vertical trace. It connects to the tiles above and below it.
// - is a horizontal trace. It connects to its left and right.
//
// F connects to the tile below it and the tile to the right.
// 7 connects to the tile below it and the tile to the left.
// L connects to the tile above it and the tile to the right.
// J connects to the tile above it and the tile to the left.
//
// There can only be two connections

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Direction {
  Up,
  Right,
  Down,
  Left,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tile {
  Obstruction,
  Damaged,
  Vertical,
  Horizontal,
  DownRight,
  DownLeft,
  UpRight,
  UpLeft,
}

impl Tile {
  fn from_char(c: char) -> Tile {
    match c {
      '#' => Tile::Obstruction,
      '.' => Tile::Damaged,
      '|' => Tile::Vertical,
      '-' => Tile::Horizontal,
      'F' => Tile::DownRight,
      '7' => Tile::DownLeft,
      'L' => Tile::UpRight,
      'J' => Tile::UpLeft,
      _ => panic!("unknown tile: {c:?}"),
    }
  }

  fn connects(self, direction: Direction) -> bool {
    match direction {
      Direction::Up => matches!(self, Tile::Vertical | Tile::UpRight | Tile::UpLeft),
      Direction::Right => matches!(self, Tile::Horizontal | Tile::DownRight | Tile::UpRight),
      Direction::Down => matches!(self, Tile::Vertical | Tile::DownRight | Tile::DownLeft),
      Direction::Left => matches!(self, Tile::Horizontal | Tile::DownLeft | Tile::UpLeft),
    }
  }

  fn print_time(self) -> u64 {
    match self {
      Tile::Obstruction | Tile::Damaged => 0,
      Tile::Vertical => 2,
      Tile::Horizontal => 3,
      Tile::DownRight => 5,
      Tile::DownLeft => 7,
      Tile::UpRight => 11,
      Tile::UpLeft => 13,
    }
  }
}

fn parse_board(input: &str) -> Vec<Vec<Tile>> {
  let mut board = Vec::new();
  for l in input.lines() {
    board.push(l.chars().map(Tile::from_char).collect());
  }

  board
}

fn board_print_time(board: &[Vec<Tile>]) -> u64 {
  let height = board.len();
  let width = board[0].len();
  let mut time: u64 = 0;

  for y in 0..height {
    for x in 0..width {
      time += board[y][x].print_time() * (1 + y as u64 + 1000 * x as u64);
    }
  }

  time
}

fn part1(board: &[Vec<Tile>]) -> u64 {
  // find x,y coords for damaged tiles
  let mut queue: Vec<(usize, usize)> = board
    .iter()
    .enumerate()
    .flat_map(|(y, row)| {
      row
        .iter()
        .enumerate()
        .filter(|(_, tile)| **tile == Tile::Damaged)
        .map(move |(x, _)| (x, y))
    })
    .collect();

  // loop until queue doesn't update
  while let Some((x, y)) = queue.pop() {}

  0
}

fn part2(input: &str) -> u64 {
  let _ = input;
  0
}

fn main() {
  let path = env::args().nth(1).unwrap_or("inputs/day09.txt".into());
  let raw = fs::read_to_string(&path).expect(&path);
  let input = raw.trim();
  let board = parse_board(input);
  println!("Part 1: {}", part1(&board));
  println!("Part 2: {}", part2(input));
}

#[cfg(test)]
mod tests {
  use super::*;

  const EXAMPLE: &str = "\
...#..
......
F...F.
L..7..
......
...#..";

  const SMALL: &str = "\
F-7
|#|
L-J";

  const LARGE: &str = "\
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";

  const EXAMPLE_SOLVED: &str = "\
F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ";

  const LARGE_SOLVED: &str = "\
F7F-.....7
|||F..|L..
..||FJL-..
...LJF-..J
L..7#L..-7
F..JF-.F7|
|F7#L..|||
|||F...JLJ
||||..---7
LJLJL----J";

  #[test]
  fn board_print_time_example() {
    assert_eq!(board_print_time(&parse_board(EXAMPLE_SOLVED)), 290521);
  }

  #[test]
  fn board_print_time_small() {
    assert_eq!(board_print_time(&parse_board(SMALL)), 50104);
  }

  #[test]
  fn board_print_time_large() {
    assert_eq!(board_print_time(&parse_board(LARGE_SOLVED)), 1853455);
  }

  #[test]
  fn part1_example() {
    assert_eq!(part1(&parse_board(EXAMPLE)), 290521);
  }

  #[test]
  fn part1_small() {
    assert_eq!(part1(&parse_board(SMALL)), 50104);
  }

  #[test]
  fn part1_large() {
    assert_eq!(part1(&parse_board(LARGE)), 1853455);
  }

  #[test]
  fn part2_example() {
    assert_eq!(part2(EXAMPLE), 0);
  }
}
