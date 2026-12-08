use advent_of_code_2026::io;

struct Parameters {
    seed: String,
    start: usize,
    length: usize,
}

impl Parameters {
    fn parse(input: &str) -> Parameters {
        let mut seed = None;
        let mut start = None;
        let mut length = None;

        for line in io::parse_lines(input) {
            match line.split_whitespace().collect::<Vec<_>>().as_slice() {
                ["Seed:", s] => seed = Some(s.to_string()),
                ["Password", "start:", ps] => start = Some(ps.parse().unwrap()),
                ["Password", "length:", pl] => length = Some(pl.parse().unwrap()),
                _ => panic!("unexpected parameter"),
            }
        }

        Self {
            seed: seed.expect("missing seed"),
            start: start.expect("missing start"),
            length: length.expect("missing length"),
        }
    }
}

fn part1(input: &str) -> String {
    let params = Parameters::parse(input);
    let start = params.start - 1;
    let mut password = params.seed;
    let mut i = 0;
    while password.len() < start + params.length {
        let chunk: String = password[i..2 * i + 1].chars().rev().collect();
        password.push_str(&chunk);
        i += 1;
    }
    password[start..start + params.length].to_string()
}

fn part2(_input: &str) -> String {
    "".to_string()
}

fn main() {
    let input = io::read_text("inputs/day08.txt");
    println!("Day 08, part 1: {}", part1(&input));
    println!("Day 08, part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "\
Seed: abcde
Password start: 60
Password length: 8
";

    #[test]
    fn test_part1() {
        assert_eq!(part1(SAMPLE), "dceacbed");
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(SAMPLE), "");
    }
}
