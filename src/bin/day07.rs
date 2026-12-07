use std::{
  collections::{HashMap, HashSet},
  env,
  fmt::Write,
  fs,
  process::Output,
};

enum Direction<'a> {
  At { x: i64, y: i64 },
  From { x: i64, y: i64, id: &'a str },
  Between { a: &'a str, b: &'a str },
}

fn part1(input: &str) -> (i64, i64) {
  let directions: HashMap<&str, Direction> = input
    .lines()
    .map(|line| {
      let (id, rest) = line.split_once(" is ").unwrap();

      if rest.contains("at") {
        let (x, y) = rest[3..].split_once(',').unwrap();

        (
          id,
          Direction::At {
            x: x.parse().unwrap(),
            y: y.parse().unwrap(),
          },
        )
      } else if rest.contains("from") {
        let (coords, from_id) = rest.split_once(" from ").unwrap();
        let (x, y) = coords.split_once(',').unwrap();

        (
          id,
          Direction::From {
            x: x.parse().unwrap(),
            y: y.parse().unwrap(),
            id: from_id,
          },
        )
      } else {
        let (a, b) = rest[8..].split_once(" and ").unwrap();
        (id, Direction::Between { a: a, b: b })
      }
    })
    .collect();

  let mut coords: HashMap<&str, (i64, i64)> = HashMap::new();
  let mut to_explore: Vec<&str> = Vec::new();
  to_explore.push("SHOVEL");

  while to_explore.len() > 0 {
    let cur = *to_explore.last().unwrap();
    match directions[cur] {
      Direction::At { x, y } => {
        coords.insert(cur, (x, y));
        to_explore.pop();
      }
      Direction::From { x, y, id } => {
        if coords.contains_key(id) {
          let (dx, dy) = coords[id];
          coords.insert(cur, (x + dx, y + dy));
          to_explore.pop();
        } else {
          to_explore.push(id);
        }
      }
      Direction::Between { a, b } => {
        if !coords.contains_key(a) {
          to_explore.push(a);
        } else if !coords.contains_key(b) {
          to_explore.push(b);
        } else {
          let a = coords[a];
          let b = coords[b];

          coords.insert(cur, ((a.0 + b.0) / 2, (a.1 + b.1) / 2));
          to_explore.pop();
        }
      }
    }
  }

  coords["SHOVEL"]
}

fn part2(input: &str) -> Output {
  let directions: HashMap<&str, Vec<Direction>> = input
    .lines()
    .map(|line| {
      let (id, rest) = line.split_once(" is ").unwrap();

      if rest.contains("at") {
        let (x, y) = rest[3..].split_once(',').unwrap();

        (
          id,
          Direction::At {
            x: x.parse().unwrap(),
            y: y.parse().unwrap(),
          },
        )
      } else if rest.contains("from") {
        let (coords, from_id) = rest.split_once(" from ").unwrap();
        let (x, y) = coords.split_once(',').unwrap();

        (
          id,
          Direction::From {
            x: x.parse().unwrap(),
            y: y.parse().unwrap(),
            id: from_id,
          },
        )
      } else {
        let (a, b) = rest[8..].split_once(" and ").unwrap();
        (id, Direction::Between { a: a, b: b })
      }
    })
    .fold(HashMap::new(), |mut map, (id, direction)| {
      map.entry(id).or_default().push(direction);
      map
    });

  let mut coords: HashMap<&str, (i64, i64)> = HashMap::new();
  loop {
    let coords_length_before = coords.len();

    for (&src_id, dirs) in &directions {
      for d in dirs {
        match d {
          Direction::At { x, y } => {
            coords.entry(src_id).or_insert((*x, *y));
          }
          Direction::From { x, y, id } => {
            if coords.contains_key(id) {
              let (dx, dy) = coords[id];
              coords.entry(src_id).or_insert((x + dx, y + dy));
            } else if coords.contains_key(src_id) {
              let (src_x, src_y) = coords[src_id];
              coords.entry(id).or_insert((src_x - x, src_y - y));
            }
          }
          Direction::Between { a, b } => {
            let known_src = coords.contains_key(src_id);
            let known_a = coords.contains_key(a);
            let known_b = coords.contains_key(b);

            if !known_src && known_a && known_b {
              let a = coords[a];
              let b = coords[b];

              coords.insert(src_id, ((a.0 + b.0) / 2, (a.1 + b.1) / 2));
            } else if known_src && !known_a && known_b {
              let src = coords[src_id];
              let b = coords[b];

              coords.insert(*a, (2 * src.0 - b.0, 2 * src.1 - b.1));
            } else if known_src && known_a && !known_b {
              let src = coords[src_id];
              let a = coords[a];

              coords.insert(*b, (2 * src.0 - a.0, 2 * src.1 - a.1));
            }
          }
        }
      }
    }

    if coords.contains_key("X") {
      break;
    }

    if coords_length_before == coords.len() {
      break; // @1
    }
  }

  // It was at @1 when I realized that I need a system of equations, and I don't
  // have the time. So, z3 instead!
  let num = |n: i64| {
    if n < 0 {
      format!("(- {})", -n)
    } else {
      n.to_string()
    }
  };

  let mut names: HashSet<&str> = HashSet::new();
  for (&src_id, dirs) in &directions {
    names.insert(src_id);
    for d in dirs {
      match d {
        Direction::At { .. } => {}
        Direction::From { id, .. } => {
          names.insert(id);
        }
        Direction::Between { a, b } => {
          names.insert(a);
          names.insert(b);
        }
      }
    }
  }

  let mut contents = String::new();
  for name in &names {
    writeln!(contents, "(declare-const x_{name} Real)").unwrap();
    writeln!(contents, "(declare-const y_{name} Real)").unwrap();
  }

  for (&src_id, dirs) in &directions {
    for d in dirs {
      match d {
        Direction::At { x, y } => {
          for (axis, v) in [("x", x), ("y", y)] {
            writeln!(contents, "(assert (= {axis}_{src_id} {}))", num(*v)).unwrap();
          }
        }
        Direction::From { x, y, id } => {
          for (axis, v) in [("x", x), ("y", y)] {
            writeln!(
              contents,
              "(assert (= {axis}_{src_id} (+ {axis}_{id} {})))",
              num(*v)
            )
            .unwrap();
          }
        }
        Direction::Between { a, b } => {
          for axis in ["x", "y"] {
            writeln!(
              contents,
              "(assert (= (* 2 {axis}_{src_id}) (+ {axis}_{a} {axis}_{b})))"
            )
            .unwrap();
          }
        }
      }
    }
  }

  writeln!(contents, "(check-sat)").unwrap();
  writeln!(contents, "(get-value (x_X y_X))").unwrap();

  let path = "day07.smt2";
  fs::write(path, &contents).unwrap();
  let result = std::process::Command::new("z3").arg(path).output();
  fs::remove_file(path).unwrap();

  result.unwrap()
}

fn main() {
  let path = env::args().nth(1).unwrap_or("inputs/day07.txt".into());
  let input = fs::read_to_string(&path).expect(&path);
  let (x, y) = part1(&input);
  println!("Part 1: {x},{y}");

  let res = part2(&input);
  println!("Part 2: {}", String::from_utf8_lossy(&res.stdout));
}

#[cfg(test)]
mod tests {
  use super::*;

  const EXAMPLE: &str = "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
";

  #[test]
  fn part1_example() {
    assert_eq!(part1(EXAMPLE), (10185, 13797));
  }
}
