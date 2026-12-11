use std::{
  cmp::Reverse,
  collections::{BinaryHeap, HashSet, VecDeque},
  env, fs, panic,
};

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy, Hash)]
struct Point {
  x: i16,
  y: i16,
}

impl Point {
  pub fn new(x: i16, y: i16) -> Point {
    Point { x: x, y: y }
  }

  pub fn manhattan_distance(&self, other: &Point) -> u64 {
    (self.x.abs_diff(other.x) + self.y.abs_diff(other.y)) as u64
  }
}

impl std::fmt::Display for Point {
  fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
    write!(f, "({}, {})", self.x, self.y)
  }
}

#[derive(PartialEq, Clone, Copy)]
enum Tile {
  Empty,
  Crystal,
  Shelter,
}

struct Region {
  robots: Vec<Point>,
  board: Vec<Vec<Tile>>,
  width: i16,
  height: i16,
}

impl Region {
  pub fn new(input: &str) -> Region {
    let mut r = Region {
      robots: Vec::new(),
      board: Vec::new(),
      width: 0,
      height: 0,
    };

    for (y, row) in input.lines().enumerate() {
      r.board.push(Vec::new());

      for (x, char) in row.chars().enumerate() {
        match char {
          '@' => {
            r.robots.push(Point::new(x as i16, y as i16));
            r.board.last_mut().unwrap().push(Tile::Empty);
          }
          '.' => {
            r.board.last_mut().unwrap().push(Tile::Empty);
          }
          'S' => {
            r.board.last_mut().unwrap().push(Tile::Shelter);
          }
          '#' => {
            r.board.last_mut().unwrap().push(Tile::Crystal);
          }
          _ => {
            panic!("Unhandled char: {char}");
          }
        }
      }
    }

    r.height = r.board.len() as i16;
    r.width = r.board[0].len() as i16;

    r
  }

  pub fn path_length(&self, start: Point) -> (u64, Point) {
    let mut explored: HashSet<Point> = HashSet::new();
    let mut queue = VecDeque::new();
    queue.push_back((start, 0));

    while let Some(path_node) = queue.pop_back() {
      let tile = self.board[path_node.0.y as usize][path_node.0.x as usize];
      if tile == Tile::Shelter {
        return (path_node.1, path_node.0);
      }

      let path_length = path_node.1 + 1;
      for (dx, dy) in [(0, 1), (0, -1), (1, 0), (-1, 0)] {
        let p = Point::new(path_node.0.x + dx, path_node.0.y + dy);

        if self.board[p.y as usize][p.x as usize] == Tile::Crystal || explored.contains(&p) {
          continue;
        }

        explored.insert(p);
        queue.push_front((p, path_length));
      }
    }

    panic!("Path not found for robot at: {start}");
  }

  pub fn all_path_lengths(&self) -> u64 {
    let mut res = 0;
    for pos in self.robots.iter() {
      let (length, _) = self.path_length(*pos);
      res += length;
    }

    res
  }

  pub fn broadcast_path_length(&self) -> u64 {
    let mut targets = Vec::new();
    for pos in self.robots.iter() {
      let (_, target) = self.path_length(*pos);
      targets.push(target);
    }

    let mut explored: HashSet<Vec<Point>> = HashSet::new();
    let mut queue = BinaryHeap::new();
    queue.push((Reverse(0), 0, self.robots.clone()));

    while let Some((_, length, positions)) = queue.pop() {
      if positions
        .iter()
        .all(|p| self.board[p.y as usize][p.x as usize] == Tile::Shelter)
      {
        return length;
      }

      if !explored.insert(positions.clone()) {
        continue;
      }

      let path_length = length + 1;
      for (dx, dy) in [(0, 1), (0, -1), (1, 0), (-1, 0)] {
        let mut robots = positions.clone();
        for robot in robots.iter_mut() {
          let p = Point::new(robot.x + dx, robot.y + dy);
          if self.board[p.y as usize][p.x as usize] != Tile::Crystal {
            *robot = p;
          }
        }

        if explored.contains(&robots) {
          continue;
        }

        let mut distance = 0;
        for (robot, target) in robots.iter().zip(targets.iter()) {
          distance = distance.max(robot.manhattan_distance(target));
        }

        let priority = path_length + distance;
        queue.push((Reverse(priority), path_length, robots));
      }
    }

    panic!("Path not found for all robots!");
  }
}

struct World {
  regions: Vec<Region>,
}

impl World {
  pub fn new(input: &str) -> World {
    let mut w = World {
      regions: Vec::new(),
    };

    for r in input.split("\n\n") {
      w.regions.push(Region::new(r));
    }

    w
  }
}

fn part1(input: &str) -> u64 {
  let w = World::new(input);
  let mut res = 1;

  for r in w.regions.iter() {
    res *= r.all_path_lengths();
  }

  res
}

fn part2(input: &str) -> u64 {
  let w = World::new(input);
  let mut res = 1;

  for r in w.regions.iter() {
    res *= r.broadcast_path_length();
  }

  res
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
  fn part2_region1() {
    let region = EXAMPLE.split("\n\n").nth(0).unwrap();
    assert_eq!(part2(region), 21);
  }

  #[test]
  fn part2_region2() {
    let region = EXAMPLE.split("\n\n").nth(1).unwrap();
    assert_eq!(part2(region), 16);
  }

  #[test]
  fn part2_region3() {
    let region = EXAMPLE.split("\n\n").nth(2).unwrap();
    assert_eq!(part2(region), 34);
  }

  #[test]
  fn part2_example() {
    assert_eq!(part2(EXAMPLE), 11424);
  }
}
