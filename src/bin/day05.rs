use advent_of_code_2026::io;
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Button {
    Add(usize),
    Mult(usize),
    Div(usize),
    Repl(usize, usize),
    Oct,
    Bksp,
}

impl Button {
    fn press(&self, value: usize) -> usize {
        match self {
            Button::Add(n) => value * 10 + n,
            Button::Mult(n) => value * n,
            Button::Div(n) => value / n,
            Button::Repl(from, to) => value
                .to_string()
                .replace(&from.to_string(), &to.to_string())
                .parse()
                .unwrap(),
            Button::Oct => format!("{value:o}").parse().unwrap(),
            Button::Bksp => value / 10,
        }
    }

    fn parse(but_str: &str) -> Button {
        let s = &but_str[1..but_str.len() - 1];
        match s {
            "oct" => Button::Oct,
            "bksp" => Button::Bksp,
            s if s.starts_with('*') => Button::Mult(s[1..].parse().unwrap()),
            s if s.starts_with('/') => Button::Div(s[1..].parse().unwrap()),
            s if s.contains("->") => {
                let (from, to) = s.split_once("->").unwrap();
                Button::Repl(from.parse().unwrap(), to.parse().unwrap())
            }
            _ => Button::Add(s.parse().unwrap()),
        }
    }
}

fn part1(input: &str) -> usize {
    let buttons = parse_input(input);
    let mut results: HashSet<(usize, usize)> = HashSet::new();
    press_with_step_limit(0, 0, &buttons, &mut results, 3);
    results
        .into_iter()
        .map(|(val, _)| val)
        .collect::<HashSet<_>>()
        .into_iter()
        .sum()
}

fn part2(input: &str) -> usize {
    let buttons = parse_input(input);
    let mut results: HashSet<usize> = HashSet::new();
    press_with_value_limit(0, &buttons, &mut results, 9999);
    results.into_iter().sum()
}

fn press_with_step_limit(
    value: usize,
    steps: usize,
    buttons: &[Button],
    memo: &mut HashSet<(usize, usize)>,
    step_limit: usize,
) {
    if memo.contains(&(value, steps)) {
        return;
    }

    memo.insert((value, steps));

    if steps >= step_limit {
        return;
    }

    for button in buttons {
        press_with_step_limit(button.press(value), steps + 1, buttons, memo, step_limit);
    }
}

fn press_with_value_limit(
    value: usize,
    buttons: &[Button],
    memo: &mut HashSet<usize>,
    value_limit: usize,
) {
    if memo.contains(&value) || value > value_limit {
        return;
    }

    memo.insert(value);

    for button in buttons {
        press_with_value_limit(button.press(value), buttons, memo, value_limit);
    }
}

fn parse_input(input: &str) -> Vec<Button> {
    input.trim().split(" ").map(Button::parse).collect()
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
