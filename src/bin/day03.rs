use advent_of_code_2026::grid::Grid;
use advent_of_code_2026::io;

fn part1(input: &str) -> usize {
    let grid = Grid::from_str(input, |ch| ch);
    let mut squares: usize = 0;
    for y in 0..grid.y_size as i64 {
        for x in 0..grid.x_size as i64 {
            if grid.get_unwrapped(y, x) == &'.' {
                continue;
            }
            for s in (x + 1)..grid.x_size as i64 {
                if (grid.get_unwrapped(y, s) == &'#')
                    && (grid.get(y + s - x, x).unwrap_or(&'.') == &'#')
                    && (grid.get(y + s - x, x + s - x).unwrap_or(&'.') == &'#')
                {
                    squares += 1;
                }
            }
        }
    }
    squares
}

fn part2(_input: &str) -> usize {
    0
}

fn main() {
    let input = io::read_text("inputs/day03.txt");
    println!("Day 03, part 1: {}", part1(&input));
    println!("Day 03, part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let sample1: &str = "\
#..#
.##.
.##.
#..#
";
        assert_eq!(part1(sample1), 2);

        let sample2: &str = "\
#.#.#
.....
#.#.#
.....
#.#.#
";
        assert_eq!(part1(sample2), 5);

        let sample3: &str = "\
#####
#####
#####
#####
#####
";
        assert_eq!(part1(sample3), 30);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(""), 0);
    }
}
