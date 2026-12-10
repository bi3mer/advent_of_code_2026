use std::{collections::VecDeque, env, fs};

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

impl Direction {
  fn offset(self) -> (isize, isize) {
    match self {
      Direction::Up => (0, -1),
      Direction::Right => (1, 0),
      Direction::Down => (0, 1),
      Direction::Left => (-1, 0),
    }
  }

  fn opposite(self) -> Direction {
    match self {
      Direction::Up => Direction::Down,
      Direction::Right => Direction::Left,
      Direction::Down => Direction::Up,
      Direction::Left => Direction::Right,
    }
  }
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

  fn directions(self) -> [Direction; 2] {
    match self {
      Tile::Vertical => [Direction::Up, Direction::Down],
      Tile::Horizontal => [Direction::Left, Direction::Right],
      Tile::DownRight => [Direction::Down, Direction::Right],
      Tile::DownLeft => [Direction::Down, Direction::Left],
      Tile::UpRight => [Direction::Up, Direction::Right],
      Tile::UpLeft => [Direction::Up, Direction::Left],
      _ => panic!("{self:?} has no directions"),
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

fn valid_shapes(board: &[Vec<Tile>], x: usize, y: usize) -> Vec<Tile> {
  let h = board.len();
  let w = board[0].len();

  let mut valid = Vec::new();
  for s in [
    Tile::Vertical,
    Tile::Horizontal,
    Tile::DownRight,
    Tile::DownLeft,
    Tile::UpRight,
    Tile::UpLeft,
  ] {
    let mut connections = 0;
    if y + 1 < h {
      let connects_up = board[y + 1][x].connects(Direction::Up);
      if s.connects(Direction::Down) && (board[y + 1][x] == Tile::Damaged || connects_up) {
        connections += 1;
      } else if connects_up {
        continue;
      }
    }

    if y > 0 {
      let connects_down = board[y - 1][x].connects(Direction::Down);
      if s.connects(Direction::Up) && (board[y - 1][x] == Tile::Damaged || connects_down) {
        connections += 1;
      } else if connects_down {
        continue;
      }
    }

    if x > 0 {
      let connects_right = board[y][x - 1].connects(Direction::Right);
      if s.connects(Direction::Left) && (board[y][x - 1] == Tile::Damaged || connects_right) {
        connections += 1;
      } else if connects_right {
        continue;
      }
    }

    if x + 1 < w {
      let connects_left = board[y][x + 1].connects(Direction::Left);
      if s.connects(Direction::Right) && (board[y][x + 1] == Tile::Damaged || connects_left) {
        connections += 1;
      } else if connects_left {
        continue;
      }
    }

    if connections == 2 {
      valid.push(s);
    }
  }

  valid
}

fn board_path_length(board: &[Vec<Tile>]) -> usize {
  board
    .iter()
    .flatten()
    .filter(|tile| **tile != Tile::Obstruction)
    .count()
}

fn part1(board: &mut [Vec<Tile>]) -> Option<u64> {
  let required_path_length = board_path_length(board);

  // find x,y coords for damaged tiles
  let mut queue: VecDeque<(usize, usize)> = board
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

  let h = board.len();
  let w = board[0].len();

  while let Some((x, y)) = queue.pop_back() {
    if board[y][x] != Tile::Damaged {
      continue;
    }

    let valid = valid_shapes(board, x, y);
    if valid.is_empty() {
      return None;
    }

    if valid.len() == 1 {
      board[y][x] = valid[0];

      let (closed_loop, required_length) = board_is_loop(board, x, y, required_path_length);
      if closed_loop && !required_length {
        return None;
      }

      for d in [
        Direction::Up,
        Direction::Right,
        Direction::Down,
        Direction::Left,
      ] {
        let (dx, dy) = d.offset();
        let nx = x.wrapping_add_signed(dx);
        let ny = y.wrapping_add_signed(dy);

        if nx < w && ny < h && board[ny][nx] == Tile::Damaged {
          queue.push_front((nx, ny));
        }
      }
    }
  }

  Some(board_print_time(board))
}

fn board_is_loop(
  board: &[Vec<Tile>],
  x: usize,
  y: usize,
  required_path_length: usize,
) -> (bool, bool) {
  let mut closed = false;
  let mut path_length = 1;
  let mut current_direction = board[y][x].directions()[0];
  let mut px = x;
  let mut py = y;

  loop {
    // I don't have to worry about values going out of bounds here
    let (dx, dy) = current_direction.offset();
    px = px.wrapping_add_signed(dx);
    py = py.wrapping_add_signed(dy);

    if px == x && py == y {
      closed = true;
      break;
    }

    if board[py][px] == Tile::Damaged {
      break;
    }

    path_length += 1;

    let [a, b] = board[py][px].directions();
    if a == current_direction.opposite() {
      current_direction = b;
    } else {
      current_direction = a;
    };
  }

  (closed, path_length == required_path_length)
}

fn board_first_damaged(board: &[Vec<Tile>]) -> Option<(usize, usize)> {
  for (y, row) in board.iter().enumerate() {
    for (x, tile) in row.iter().enumerate() {
      if *tile == Tile::Damaged {
        return Some((x, y));
      }
    }
  }

  None
}

fn part2(board: &[Vec<Tile>]) -> u64 {
  let required_path_length = board_path_length(board);

  let mut queue = Vec::new();
  queue.push(board.to_vec());
  while let Some(b) = queue.pop() {
    let Some((x, y)) = board_first_damaged(&b) else {
      return board_print_time(&b);
    };

    for s in valid_shapes(&b, x, y) {
      let mut next = b.clone();
      next[y][x] = s;

      let (closed_loop, required_length) = board_is_loop(&next, x, y, required_path_length);
      if closed_loop && !required_length {
        continue;
      }

      if part1(&mut next).is_none() {
        continue;
      }

      queue.push(next);
    }
  }

  board_print_time(board)
}

fn main() {
  let path = env::args().nth(1).unwrap_or("inputs/day09.txt".into());
  let raw = fs::read_to_string(&path).expect(&path);
  let input = raw.trim();
  let mut board = parse_board(input);

  println!("Part 1: {}", part1(&mut board).unwrap());
  println!("Part 2: {}", part2(&mut board));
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

  const EXAMPLE_LOOP: &str = "\
F-7#F7
L7|FJ|
FJLJFJ
L7F7L7
FJ|L7|
L-J#LJ";

  const LARGE_LOOP: &str = "\
F7F-7F7F-7
|||FJ||L7|
||||FJL-J|
|LJLJF---J
L--7#L---7
F--JF-7F7|
|F7#L7||||
|||F7|LJLJ
|||||L---7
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
    assert_eq!(part1(&mut parse_board(EXAMPLE)), Some(290521));
  }

  #[test]
  fn part1_small() {
    assert_eq!(part1(&mut parse_board(SMALL)), Some(50104));
  }

  #[test]
  fn part1_large() {
    assert_eq!(part1(&mut parse_board(LARGE)), Some(1853455));
  }

  #[test]
  fn board_is_loop_small() {
    assert_eq!(board_is_loop(&parse_board(SMALL), 0, 0, 8), (true, true));
  }

  #[test]
  fn board_is_loop_example() {
    assert_eq!(
      board_is_loop(&parse_board(EXAMPLE_LOOP), 0, 0, 34),
      (true, true)
    );
  }

  #[test]
  fn board_is_loop_large() {
    assert_eq!(
      board_is_loop(&parse_board(LARGE_LOOP), 0, 0, 98),
      (true, true)
    );
  }

  #[test]
  fn board_is_loop_example_damaged() {
    assert_eq!(
      board_is_loop(&parse_board(EXAMPLE_SOLVED), 0, 0, 34),
      (false, false)
    );
  }

  #[test]
  fn board_is_loop_large_damaged() {
    assert_eq!(
      board_is_loop(&parse_board(LARGE_SOLVED), 0, 0, 98),
      (false, false)
    );
  }

  #[test]
  fn part2_example() {
    assert_eq!(part2(&mut parse_board(EXAMPLE_SOLVED)), 662985);
  }

  #[test]
  fn part2_large() {
    assert_eq!(part2(&mut parse_board(LARGE_SOLVED)), 2663193);
  }
}
