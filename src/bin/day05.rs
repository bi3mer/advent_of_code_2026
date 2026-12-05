use std::{collections::HashSet, env, fs};

enum Button {
  Append(String),
  Mul(u64),
  Div(u64),
  Replace(String, String),
  Oct,
  Bksp,
}

fn parse(token: &str) -> Button {
  if token == "oct" {
    Button::Oct
  } else if token == "bksp" {
    Button::Bksp
  } else if let Some(n) = token.strip_prefix('*') {
    Button::Mul(n.parse().unwrap())
  } else if let Some(n) = token.strip_prefix('/') {
    Button::Div(n.parse().unwrap())
  } else if let Some((a, b)) = token.split_once("->") {
    Button::Replace(a.to_string(), b.to_string())
  } else {
    Button::Append(token.to_string())
  }
}

fn press(v: u64, button: &Button) -> u64 {
  match button {
    Button::Append(s) if v == 0 => s.parse().unwrap(),
    Button::Append(s) => format!("{v}{s}").parse().unwrap(),
    Button::Mul(a) => v * a,
    Button::Div(a) => v / a,
    Button::Replace(a, b) => v.to_string().replace(a.as_str(), b).parse().unwrap(),
    Button::Oct => format!("{v:o}").parse().unwrap(),
    Button::Bksp => v / 10,
  }
}

fn part1(buttons: &[Button]) -> u64 {
  let mut unique_numbers = HashSet::new();
  let mut to_explore: Vec<Vec<usize>> = Vec::new();
  to_explore.push(vec![]);

  while to_explore.len() > 0 {
    let button_presses = to_explore.pop().unwrap();
    let mut sum = 0;
    for &button_index in &button_presses {
      sum = press(sum, &buttons[button_index]);
    }

    unique_numbers.insert(sum);

    if button_presses.len() < 3 {
      for i in 0..buttons.len() {
        let mut clone = button_presses.clone();
        clone.push(i);
        to_explore.push(clone);
      }
    }
  }

  unique_numbers.iter().sum()
}

fn part2(buttons: &[Button]) -> u64 {
  let mut seen: HashSet<u64> = HashSet::new();
  let mut to_explore: Vec<u64> = Vec::new();
  to_explore.push(0);

  while to_explore.len() > 0 {
    let sum = to_explore.pop().unwrap();
    for b in buttons {
      let new_sum = press(sum, b);
      if new_sum < 10_000 && !seen.contains(&new_sum) {
        seen.insert(new_sum);
        to_explore.push(new_sum);
      }
    }
  }

  seen.iter().sum()
}

fn main() {
  let path = env::args().nth(1).unwrap_or("inputs/day05.txt".into());
  let input = fs::read_to_string(&path).expect(&path);
  let buttons: Vec<Button> = input
    .split_whitespace()
    .map(|token| parse(token.trim_matches(|c| c == '[' || c == ']')))
    .collect();
  println!("Part 1: {}", part1(&buttons));
  println!("Part 2: {}", part2(&buttons));
}

#[cfg(test)]
mod tests {
  use super::*;

  const EXAMPLE: &str = "\
[9] [*9] [/2] [1->9] [oct] [bksp]
";

  fn example_buttons() -> Vec<Button> {
    EXAMPLE
      .split_whitespace()
      .map(|token| parse(token.trim_matches(|c| c == '[' || c == ']')))
      .collect()
  }

  #[test]
  fn part1_example() {
    assert_eq!(part1(&example_buttons()), 4268);
  }

  #[test]
  fn part2_example() {
    assert_eq!(part2(&example_buttons()), 35332647);
  }
}
