use advent_of_code_2026::io;

const MODIFIER: usize = 100000000000000;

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
    search_password(&params, 0)
}

fn part2(input: &str) -> String {
    let params = Parameters::parse(input);
    search_password(&params, MODIFIER)
}

fn char_at(seed: &[u8], mut pos: usize) -> char {
    let l = seed.len();
    while pos >= l {
        let d = pos - l;
        let mut i = (2 * d).isqrt();
        while i * (i + 1) / 2 > d {
            i -= 1;
        }
        while (i + 1) * (i + 2) / 2 <= d {
            i += 1;
        }
        let off = d - i * (i + 1) / 2;
        pos = 2 * i - off;
    }
    seed[pos] as char
}

fn search_password(params: &Parameters, offset: usize) -> String {
    let start = params.start - 1 + offset;
    let seed = params.seed.as_bytes();
    (start..start + params.length)
        .map(|pos| char_at(seed, pos))
        .collect()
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
        assert_eq!(part2(SAMPLE), "edebcaac");
    }
}
