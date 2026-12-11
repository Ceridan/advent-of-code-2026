use advent_of_code_2026::io;

fn part1(input: &str, item: i128) -> i128 {
    let mut acc = item;
    for line in io::parse_lines(input) {
        match line.split_whitespace().collect::<Vec<_>>().as_slice() {
            ["acc", "=", "acc", "+", x] => acc += x.parse::<i128>().unwrap(),
            ["acc", "=", "acc", "+", x, "if", "acc", "<", y] => {
                if acc < y.parse::<i128>().unwrap() {
                    acc += x.parse::<i128>().unwrap();
                }
            }
            ["acc", "=", "acc", "+", x, "if", "acc", ">", y] => {
                if acc > y.parse::<i128>().unwrap() {
                    acc += x.parse::<i128>().unwrap();
                }
            }
            ["acc", "=", x, "-", "acc"] => acc = x.parse::<i128>().unwrap() - acc,
            ["acc", "=", x, "-", "acc", "if", "acc", "<", y] => {
                if acc < y.parse::<i128>().unwrap() {
                    acc = x.parse::<i128>().unwrap() - acc;
                }
            }
            ["acc", "=", x, "-", "acc", "if", "acc", ">", y] => {
                if acc > y.parse::<i128>().unwrap() {
                    acc = x.parse::<i128>().unwrap() - acc;
                }
            }
            _ => panic!("unexpected instruction"),
        }
    }
    acc
}

fn part2(_input: &str) -> i128 {
    0
}

fn main() {
    let input = io::read_text("inputs/day11.txt");
    println!("Day 11, part 1: {}", part1(&input, 2026));
    println!("Day 11, part 2: {}", part2(&input));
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
        assert_eq!(part2(SAMPLE), 0);
    }
}
