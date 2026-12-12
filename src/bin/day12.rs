use std::{
  cmp::Reverse,
  collections::{BinaryHeap, HashMap, HashSet},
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Door {
  Up,
  Right,
  Down,
  Left,
}

impl Door {
  fn all() -> [Door; 4] {
    [Door::Up, Door::Right, Door::Down, Door::Left]
  }

  fn position(self, size: usize) -> Point {
    let middle = (size / 2) as i16;
    let last = (size - 1) as i16;

    match self {
      Door::Up => Point::new(middle, 0),
      Door::Right => Point::new(last, middle),
      Door::Down => Point::new(middle, last),
      Door::Left => Point::new(0, middle),
    }
  }

  fn offset(self) -> (i16, i16) {
    match self {
      Door::Up => (0, -1),
      Door::Right => (1, 0),
      Door::Down => (0, 1),
      Door::Left => (-1, 0),
    }
  }

  fn opposite(self) -> Door {
    match self {
      Door::Up => Door::Down,
      Door::Right => Door::Left,
      Door::Down => Door::Up,
      Door::Left => Door::Right,
    }
  }
}

#[derive(Clone, Debug, Copy, PartialEq)]
enum Tile {
  Empty,
  Occupied,
}

struct Room {
  id: char,
  width: usize,
  height: usize,
  recursive: Vec<Vec<char>>,
  mundane: Vec<Vec<Tile>>,
}

impl Room {
  pub fn new() -> Room {
    Room {
      id: ' ',
      width: 0,
      height: 0,
      recursive: Vec::new(),
      mundane: Vec::new(),
    }
  }

  pub fn door_distances(&self) -> [[Option<u64>; 4]; 4] {
    let mut distances = [[None; 4]; 4];
    let size = self.mundane.len();

    for start in Door::all() {
      for end in Door::all() {
        distances[start as usize][end as usize] =
          a_star(&self.mundane, start.position(size), end.position(size));
      }
    }

    distances
  }

  pub fn block_distances(
    &self,
    previous: &HashMap<char, [[Option<u64>; 4]; 4]>,
  ) -> [[Option<u64>; 4]; 4] {
    let mut distances = [[None; 4]; 4];
    let size = self.recursive.len();

    for start in Door::all() {
      for end in Door::all() {
        distances[start as usize][end as usize] = self.search(
          previous,
          (start.position(size), start),
          (end.position(size), end),
        );
      }
    }

    distances
  }

  fn search(
    &self,
    previous: &HashMap<char, [[Option<u64>; 4]; 4]>,
    start: (Point, Door),
    finish: (Point, Door),
  ) -> Option<u64> {
    let size = self.recursive.len() as i16;
    let mut explored: HashSet<(Point, Door)> = HashSet::new();
    let mut queue = BinaryHeap::new();
    queue.push((Reverse(0), start.0, start.1));

    while let Some((Reverse(length), p, door)) = queue.pop() {
      if (p, door) == finish {
        return Some(length);
      }

      if !explored.insert((p, door)) {
        continue;
      }

      let name = self.recursive[p.y as usize][p.x as usize];
      for other in Door::all() {
        if other == door || explored.contains(&(p, other)) {
          continue;
        }

        if let Some(cost) = previous[&name][door as usize][other as usize] {
          queue.push((Reverse(length + cost), p, other));
        }
      }

      let (dx, dy) = door.offset();
      let next = Point::new(p.x + dx, p.y + dy);
      if next.x < 0 || next.y < 0 || next.x >= size || next.y >= size {
        continue;
      }

      let arrive = door.opposite();
      if !explored.contains(&(next, arrive)) {
        queue.push((Reverse(length + 1), next, arrive));
      }
    }

    None
  }
}

fn parse(input: &str) -> HashMap<char, Room> {
  let mut map = HashMap::new();
  let mut lines = input.lines();

  while let Some(header) = lines.next() {
    let mut r = Room::new();
    r.id = header.chars().nth(6).unwrap();
    assert!(!map.contains_key(&r.id));

    // read recursive room
    lines.next();
    while let Some(row) = lines.next() {
      if row.is_empty() {
        break;
      }

      r.recursive.push(row.chars().collect());
      r.height += 1;
    }

    r.width = r.recursive[0].len();

    // read mundane room
    while let Some(row) = lines.next() {
      if row.is_empty() {
        break;
      }

      let mut tile_row = Vec::new();
      for c in row.chars() {
        tile_row.push(match c {
          '#' => Tile::Occupied,
          '.' => Tile::Empty,
          _ => {
            panic!("Unhandled tile: {c}")
          }
        });
      }

      r.mundane.push(tile_row);
    }

    // skip new line at end and add new room
    lines.next();
    map.insert(r.id, r);
  }

  map
}

fn a_star(grid: &[Vec<Tile>], start: Point, finish: Point) -> Option<u64> {
  let height = grid.len() as i16;
  let width = grid[0].len() as i16;

  let mut explored: HashSet<Point> = HashSet::new();
  let mut queue = BinaryHeap::new();
  queue.push((Reverse(0), 0, start));

  while let Some((_, length, p)) = queue.pop() {
    if p == finish {
      return Some(length);
    }

    if !explored.insert(p) {
      continue;
    }

    let path_length = length + 1;
    for (dx, dy) in [(0, 1), (0, -1), (1, 0), (-1, 0)] {
      let next = Point::new(p.x + dx, p.y + dy);

      if next.x < 0 || next.y < 0 || next.x >= width || next.y >= height {
        continue;
      }

      if grid[next.y as usize][next.x as usize] == Tile::Occupied || explored.contains(&next) {
        continue;
      }

      let priority = path_length + next.manhattan_distance(&finish);
      queue.push((Reverse(priority), path_length, next));
    }
  }

  None
}

fn part1(rooms: &HashMap<char, Room>) -> u64 {
  let t = &rooms[&'T'];
  let mut distances = HashMap::new();

  for (id, room) in rooms.iter() {
    distances.insert(*id, room.door_distances());
  }

  for _ in 0..8 {
    let mut next = HashMap::new();
    for (id, room) in rooms.iter() {
      next.insert(*id, room.block_distances(&distances));
    }

    distances = next;
  }

  let mut explored: HashSet<(Point, Door)> = HashSet::new();
  let mut queue = BinaryHeap::new();

  // populate queue
  let size = t.recursive.len() as i16;
  for y in 0..size {
    queue.push((Reverse(0), Point::new(0, y), Door::Left));
  }

  // explore to find end
  while let Some((Reverse(length), p, door)) = queue.pop() {
    if p.x == size - 1 && door == Door::Right {
      return length;
    }

    if !explored.insert((p, door)) {
      continue;
    }

    let name = t.recursive[p.y as usize][p.x as usize];
    for other in Door::all() {
      if other == door || explored.contains(&(p, other)) {
        continue;
      }

      if let Some(cost) = distances[&name][door as usize][other as usize] {
        queue.push((Reverse(length + cost), p, other));
      }
    }

    let (dx, dy) = door.offset();
    let next = Point::new(p.x + dx, p.y + dy);
    if next.x < 0 || next.y < 0 || next.x >= size || next.y >= size {
      continue;
    }

    let arrive = door.opposite();
    if !explored.contains(&(next, arrive)) {
      queue.push((Reverse(length + 1), next, arrive));
    }
  }

  panic!("No path from left to right");
}

fn part2(input: &str) -> u64 {
  let _ = input;
  0
}

fn main() {
  let path = env::args().nth(1).unwrap_or("inputs/day12.txt".into());
  let input = fs::read_to_string(&path).expect(&path);
  let rooms = parse(&input);

  println!("Part 1: {}", part1(&rooms));
  println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
  use super::*;

  const EXAMPLE: &str = "\
Room \"T\":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room \"t\":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room \"9\":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room \"2\":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##
";

  #[test]
  fn part1_example() {
    assert_eq!(part1(&parse(EXAMPLE)), 19472200);
  }

  #[test]
  fn part2_example() {
    assert_eq!(part2(EXAMPLE), 0);
  }
}
