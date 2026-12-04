use advent_of_code_2026::io::{self, parse_lines};

fn part1(input: &str) -> usize {
    let lines = parse_lines(input);
    let mut total_size = 0;
    for code in lines {
        total_size += build_program(code);
    }
    total_size
}

fn part2(input: &str) -> usize {
    let lines = parse_lines(input);
    let barcode = lines.join("");
    build_program(&barcode)
}

fn build_program(code: &str) -> usize {
    for size in 1..=code.len() {
        let mut patterns = vec!['?'; size];
        let mut is_found = true;
        for (i, ch) in code.chars().enumerate() {
            let k = i % size;
            if patterns[k] == '?' {
                patterns[k] = ch;
                continue;
            }
            if patterns[k] != ch && ch != '?' {
                is_found = false;
                break;
            }
        }

        if is_found {
            return size;
        }
    }
    panic!("program not found");
}

fn main() {
    let input = io::read_text("inputs/day04.txt");
    println!("Day 04, part 1: {}", part1(&input));
    println!("Day 04, part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let sample: &str = "\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
";
        assert_eq!(part1(sample), 16);
    }

    #[test]
    fn test_part2() {
        let sample: &str = "\
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
 ";
        assert_eq!(part2(sample), 16);
    }
}
