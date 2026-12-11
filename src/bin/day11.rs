use advent_of_code_2026::io;

type Interval = (i128, i128);

#[derive(Clone, Copy)]
enum Cond {
    None,
    Lt(i128),
    Gt(i128),
}

#[derive(Clone, Copy)]
enum Op {
    Add(i128),
    Sub(i128),
}

struct Instruction {
    op: Op,
    cond: Cond,
}

fn parse(input: &str) -> Vec<Instruction> {
    let lines = io::parse_lines(input);
    let mut instructions: Vec<Instruction> = Vec::with_capacity(lines.len());
    for line in lines {
        let instr = match line.split_whitespace().collect::<Vec<_>>().as_slice() {
            ["acc", "=", "acc", "+", x] => Instruction {
                op: Op::Add(x.parse::<i128>().unwrap()),
                cond: Cond::None,
            },
            ["acc", "=", "acc", "+", x, "if", "acc", "<", y] => Instruction {
                op: Op::Add(x.parse::<i128>().unwrap()),
                cond: Cond::Lt(y.parse::<i128>().unwrap()),
            },
            ["acc", "=", "acc", "+", x, "if", "acc", ">", y] => Instruction {
                op: Op::Add(x.parse::<i128>().unwrap()),
                cond: Cond::Gt(y.parse::<i128>().unwrap()),
            },
            ["acc", "=", x, "-", "acc"] => Instruction {
                op: Op::Sub(x.parse::<i128>().unwrap()),
                cond: Cond::None,
            },
            ["acc", "=", x, "-", "acc", "if", "acc", "<", y] => Instruction {
                op: Op::Sub(x.parse::<i128>().unwrap()),
                cond: Cond::Lt(y.parse::<i128>().unwrap()),
            },
            ["acc", "=", x, "-", "acc", "if", "acc", ">", y] => Instruction {
                op: Op::Sub(x.parse::<i128>().unwrap()),
                cond: Cond::Gt(y.parse::<i128>().unwrap()),
            },
            _ => panic!("unexpected instruction"),
        };
        instructions.push(instr);
    }
    instructions
}

fn trim_left((l, r): Interval, floor: i128) -> Option<Interval> {
    let l = l.max(floor);
    (l <= r).then_some((l, r))
}

fn trim_right((l, r): Interval, ceilling: i128) -> Option<Interval> {
    let r = r.min(ceilling);
    (l <= r).then_some((l, r))
}

fn merge_intervals(mut intervals: Vec<Interval>) -> Vec<Interval> {
    if intervals.is_empty() {
        return intervals;
    }

    intervals.sort_unstable();

    let mut merged = Vec::new();
    let (mut lc, mut rc) = intervals[0];
    for (l, r) in intervals.into_iter().skip(1) {
        if l <= rc + 1 {
            rc = rc.max(r);
        } else {
            merged.push((lc, rc));
            (lc, rc) = (l, r);
        }
    }
    merged.push((lc, rc));
    merged
}

fn part1(input: &str, item: i128) -> i128 {
    let instructions = parse(input);
    let mut acc = item;
    for instr in instructions {
        let apply = match instr.cond {
            Cond::None => true,
            Cond::Lt(y) => acc < y,
            Cond::Gt(y) => acc > y,
        };

        if !apply {
            continue;
        }

        acc = match instr.op {
            Op::Add(x) => x + acc,
            Op::Sub(x) => x - acc,
        }
    }
    acc
}

fn part2(input: &str, item: i128) -> i128 {
    let instructions = parse(input);
    let mut intervals: Vec<Interval> = vec![(item, item)];
    for instr in instructions.into_iter().rev() {
        let mut next_intervals = Vec::with_capacity(intervals.len() * 2);
        for (l, r) in intervals {
            let inv_op = match instr.op {
                Op::Add(x) => (l - x, r - x),
                Op::Sub(x) => (x - r, x - l),
            };

            match instr.cond {
                Cond::None => next_intervals.push(inv_op),
                Cond::Lt(y) => {
                    next_intervals.extend(trim_right(inv_op, y - 1));
                    next_intervals.extend(trim_left((l, r), y));
                }
                Cond::Gt(y) => {
                    next_intervals.extend(trim_left(inv_op, y + 1));
                    next_intervals.extend(trim_right((l, r), y));
                }
            }
        }
        intervals = merge_intervals(next_intervals);
    }
    intervals.into_iter().map(|(l, r)| r - l + 1).sum()
}

fn main() {
    let input = io::read_text("inputs/day11.txt");
    println!("Day 11, part 1: {}", part1(&input, 2026));
    println!("Day 11, part 2: {}", part2(&input, 2026));
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "\
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
";

    #[test]
    fn test_part1() {
        assert_eq!(part1(SAMPLE, 2026), 3545);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(SAMPLE, 2026), 40);
    }
}
