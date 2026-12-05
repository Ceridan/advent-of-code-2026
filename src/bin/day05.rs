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
    press_recursive(0, 0, &buttons, &mut results);
    results
        .into_iter()
        .map(|(val, _)| val)
        .collect::<HashSet<_>>()
        .into_iter()
        .sum()
}

fn part2(_input: &str) -> usize {
    0
}

fn press_recursive(
    value: usize,
    steps: usize,
    buttons: &[Button],
    memo: &mut HashSet<(usize, usize)>,
) {
    if memo.contains(&(value, steps)) {
        return;
    }

    memo.insert((value, steps));

    if steps == 3 {
        return;
    }

    for button in buttons {
        press_recursive(button.press(value), steps + 1, buttons, memo);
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
        assert_eq!(part2(SAMPLE), 0);
    }
}
