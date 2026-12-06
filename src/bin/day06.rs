use std::{collections::HashSet, env, fs};

fn parse(input: &str) -> Vec<HashSet<u16>> {
  let mut connections: Vec<HashSet<u16>> = Vec::new();
  for l in input.lines() {
    let data = l.split_once("-").unwrap();
    let src = data.0.parse::<u16>().unwrap();

    for tgt in data.1.split(',') {
      let tgt = tgt.parse::<u16>().unwrap();
      let highest = src.max(tgt) as usize;
      if connections.len() <= highest {
        connections.resize(highest + 1, HashSet::new());
      }

      connections[src as usize].insert(tgt);
      connections[tgt as usize].insert(src);
    }
  }

  connections
}

fn build_grid(connections: &[HashSet<u16>]) -> Vec<Vec<u16>> {
  // set up corner
  let n = connections.iter().filter(|s| !s.is_empty()).count().isqrt(); // there can be unused lights
  let mut grid = vec![vec![0u16; n]; n];

  let mut placed = HashSet::new();
  let corner = connections.iter().position(|s| s.len() == 2).unwrap() as u16;
  grid[0][0] = corner;
  placed.insert(corner);

  // place first row
  for c in 1..(n - 1) {
    let previous = grid[0][c - 1];
    for &neighbor in &connections[previous as usize] {
      if connections[neighbor as usize].len() == 3 && !placed.contains(&neighbor) {
        grid[0][c] = neighbor;
        placed.insert(neighbor);
        break;
      }
    }
  }

  // place other corner
  {
    let previous = grid[0][n - 2];
    for &neighbor in &connections[previous as usize] {
      if connections[neighbor as usize].len() == 2 {
        grid[0][n - 1] = neighbor;
        placed.insert(neighbor);
        break;
      }
    }
  }

  // build graph (I could be smart and stop at (n/2, n/2), but I'm lazy)
  for r in 1..n {
    for c in 0..n {
      let above = grid[r - 1][c];
      for &neighbor in &connections[above as usize] {
        if !placed.contains(&neighbor) {
          grid[r][c] = neighbor;
          placed.insert(neighbor);
          break;
        }
      }
    }
  }

  grid
}

fn part1(connections: &[HashSet<u16>]) -> u64 {
  let grid = build_grid(connections);
  let n = grid.len();
  grid[n / 2][n / 2] as u64
}

fn part2(connections: &[HashSet<u16>], anchors: [(u16, (i64, i64)); 3], target: u16) -> (i64, i64) {
  let grid = build_grid(connections);
  let n = grid.len();

  // find anchor cells
  let old_anchor = anchors.map(|(id, _)| {
    let (r, c) = grid
      .iter()
      .enumerate()
      .find_map(|(r, row)| row.iter().position(|&x| x == id).map(|c| (r, c)))
      .unwrap();
    (id, (r as i64, c as i64))
  });

  // compute offset
  let orientations: [fn(i64, i64) -> (i64, i64); 8] = [
    |r, c| (r, c),
    |r, c| (r, -c),
    |r, c| (-r, c),
    |r, c| (-r, -c),
    |r, c| (c, r),
    |r, c| (c, -r),
    |r, c| (-c, r),
    |r, c| (-c, -r),
  ];
  for &o in &orientations {
    let offsets = [0, 1, 2].map(|i| {
      let (r, c) = old_anchor[i].1;
      let (x, y) = o(r, c);
      (anchors[i].1.0 - x, anchors[i].1.1 - y)
    });

    if offsets[0] == offsets[1] && offsets[1] == offsets[2] {
      for r in 0..n {
        for c in 0..n {
          if grid[r][c] == target {
            let (x, y) = o(r as i64, c as i64);
            return (x + offsets[0].0, y + offsets[0].1);
          }
        }
      }
    }
  }

  panic!("Not possible to be here!");
}

fn main() {
  let path = env::args().nth(1).unwrap_or("inputs/day06.txt".into());
  let input = fs::read_to_string(&path).expect(&path);
  let connections = parse(&input);

  println!("Part 1: {}", part1(&connections));
  let (x, y) = part2(
    &connections,
    [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))],
    2026,
  );
  println!("Part 2: {x},{y}");
}

#[cfg(test)]
mod tests {
  use super::*;

  const EXAMPLE: &str = "\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
";

  #[test]
  fn part1_example() {
    assert_eq!(part1(&parse(EXAMPLE)), 6);
  }

  #[test]
  fn part2_example() {
    let anchors = [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))];
    assert_eq!(part2(&parse(EXAMPLE), anchors, 7), (12, 22));
  }
}
