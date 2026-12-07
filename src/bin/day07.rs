use advent_of_code_2026::{io, point2d::Point2D};
use std::collections::HashMap;

type Rules = HashMap<String, Rule>;

enum Rule {
    At(Point2D),
    Offset(i64, i64, String),
    Between(String, String),
}

impl Rule {
    fn parse(input: &str) -> Rules {
        let instructions = io::parse_lines(input);
        let mut rules: Rules = HashMap::new();
        for instr in instructions {
            let parts: Vec<&str> = instr.split_whitespace().collect();
            let (id, rule) = match parts.as_slice() {
                [id, "is", "at", coords] => (*id, Self::At(Point2D::parse(coords))),
                [id, "is", offset, "from", from] => {
                    let (dx, dy) = offset.split_once(',').unwrap();
                    (
                        *id,
                        Self::Offset(dx.parse().unwrap(), dy.parse().unwrap(), from.to_string()),
                    )
                }
                [id, "is", "between", a, "and", b] => {
                    (*id, Self::Between(a.to_string(), b.to_string()))
                }
                _ => panic!("unexpected instruction: {instr}"),
            };
            rules.insert(id.to_string(), rule);
        }
        rules
    }
}

fn part1(input: &str) -> Point2D {
    let rules = Rule::parse(input);
    let mut seen: HashMap<String, Point2D> = HashMap::new();
    search_location(&rules, &mut seen, "SHOVEL")
}

fn part2(_input: &str) -> usize {
    0
}

fn search_location(rules: &Rules, memo: &mut HashMap<String, Point2D>, target: &str) -> Point2D {
    if let Some(&loc) = memo.get(target) {
        return loc;
    }

    let loc = match &rules[target] {
        Rule::At(p) => *p,
        Rule::Offset(dx, dy, from) => {
            let p = search_location(rules, memo, from);
            Point2D {
                x: p.x + dx,
                y: p.y + dy,
            }
        }
        Rule::Between(s1, s2) => {
            let p1 = search_location(rules, memo, s1);
            let p2 = search_location(rules, memo, s2);
            Point2D {
                x: (p1.x + p2.x) / 2,
                y: (p1.y + p2.y) / 2,
            }
        }
    };
    memo.insert(target.to_string(), loc);
    loc
}

fn main() {
    let input = io::read_text("inputs/day07.txt");
    println!("Day 07, part 1: {}", part1(&input));
    println!("Day 07, part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "\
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
    fn test_part1() {
        assert_eq!(part1(SAMPLE), Point2D { x: 10185, y: 13797 });
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(SAMPLE), 0);
    }
}
