use advent_of_code_2026::io;
use std::collections::{HashSet, VecDeque};

const MAX_STEPS: usize = 3;
const MAX_VALUE: usize = 9999;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Button {
    Append(usize),
    Mult(usize),
    Div(usize),
    Repl(usize, usize),
    Oct,
    Bksp,
}

impl Button {
    fn press(self, value: usize) -> usize {
        match self {
            Self::Append(n) => value * 10 + n,
            Self::Mult(n) => value * n,
            Self::Div(n) => value / n,
            Self::Repl(from, to) => value
                .to_string()
                .replace(&from.to_string(), &to.to_string())
                .parse()
                .unwrap(),
            Self::Oct => format!("{value:o}").parse().unwrap(),
            Self::Bksp => value / 10,
        }
    }

    fn parse(but_str: &str) -> Button {
        let s = but_str.trim_matches(['[', ']']);
        match s {
            "oct" => Self::Oct,
            "bksp" => Self::Bksp,
            s if s.starts_with('*') => Self::Mult(s[1..].parse().unwrap()),
            s if s.starts_with('/') => Self::Div(s[1..].parse().unwrap()),
            s if s.contains("->") => {
                let (from, to) = s.split_once("->").unwrap();
                Self::Repl(from.parse().unwrap(), to.parse().unwrap())
            }
            _ => Self::Append(s.parse().unwrap()),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Limit {
    Step(usize),
    Value(usize),
}

impl Limit {
    fn allows(self, value: usize, steps: usize) -> bool {
        match self {
            Self::Step(limit) => steps <= limit,
            Self::Value(limit) => value <= limit,
        }
    }
}

fn part1(input: &str) -> usize {
    let buttons = parse_input(input);
    search_reachable(&buttons, Limit::Step(MAX_STEPS))
        .into_iter()
        .sum()
}

fn part2(input: &str) -> usize {
    let buttons = parse_input(input);
    search_reachable(&buttons, Limit::Value(MAX_VALUE))
        .into_iter()
        .sum()
}

fn search_reachable(buttons: &[Button], limit: Limit) -> HashSet<usize> {
    let mut visited = HashSet::from([0]);
    let mut queue = VecDeque::from([(0, 0)]);
    while let Some((value, steps)) = queue.pop_front() {
        for button in buttons {
            let next_value = button.press(value);
            if limit.allows(next_value, steps + 1) && visited.insert(next_value) {
                queue.push_back((next_value, steps + 1));
            }
        }
    }
    visited
}

fn parse_input(input: &str) -> Vec<Button> {
    input.split_whitespace().map(Button::parse).collect()
}

fn main() {
    let input = io::read_text("inputs/day05.txt");
    println!("Day 05, part 1: {}", part1(&input));
    println!("Day 05, part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn test_part1() {
        assert_eq!(part1(SAMPLE), 4268);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(SAMPLE), 35332647);
    }
}
