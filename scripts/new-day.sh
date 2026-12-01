#!/usr/bin/env bash
# Create src/bin/dayNN.rs and fetch the input.
# Usage: scripts/new-day.sh <day>
# Set AOC_SESSION to your adventofcode.com session cookie to download the input.
set -euo pipefail
cd "$(dirname "$0")/.."

day=${1:?usage: scripts/new-day.sh <day>}
n=$((10#$day))
nn=$(printf '%02d' "$n")
file="src/bin/day${nn}.rs"

if [[ -e $file ]]; then
    echo "$file already exists"
else
    cat > "$file" <<RS
use std::{env, fs};

fn part1(input: &str) -> u64 {
    let _ = input;
    0
}

fn part2(input: &str) -> u64 {
    let _ = input;
    0
}

fn main() {
    let path = env::args().nth(1).unwrap_or("inputs/day${nn}.txt".into());
    let input = fs::read_to_string(&path).expect(&path);
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\\
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 0);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 0);
    }
}
RS
    echo "created $file"
fi

mkdir -p inputs
input="inputs/day${nn}.txt"
if [[ -s $input ]]; then
    echo "$input already present"
elif [[ -n ${AOC_SESSION:-} ]]; then
    curl -fsS --cookie "session=${AOC_SESSION}" \
        -A "${AOC_USER_AGENT:-aoc2026 rust template}" \
        "https://adventofcode.com/2026/day/${n}/input" -o "$input"
    echo "downloaded $input"
else
    touch "$input"
    echo "AOC_SESSION not set; paste your input into $input"
fi
