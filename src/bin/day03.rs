use advent_of_code_2026::grid::Grid;
use advent_of_code_2026::io;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Depth {
    OneRow,
    AllRows,
}

fn part1(input: &str) -> usize {
    let grid = Grid::from_str(input, |ch| ch);
    calculate_squares(&grid, Depth::OneRow)
}

fn part2(input: &str) -> usize {
    let grid = Grid::from_str(input, |ch| ch);
    calculate_squares(&grid, Depth::AllRows)
}

fn calculate_squares(grid: &Grid<char>, depth: Depth) -> usize {
    let mut squares: usize = 0;
    for y in 0..grid.y_size as i64 {
        for x in 0..grid.x_size as i64 {
            if grid.get_unwrapped(y, x) == &'.' {
                continue;
            }
            let y_limit = match depth {
                Depth::OneRow => y + 1,
                Depth::AllRows => grid.y_size as i64,
            };
            for ys in y..y_limit {
                for xs in (x + 1)..grid.x_size as i64 {
                    if (grid.get_unwrapped(ys, xs) == &'#')
                        && (grid.get(y + (xs - x), x - (ys - y)).unwrap_or(&'.') == &'#')
                        && (grid.get(ys + (xs - x), xs - (ys - y)).unwrap_or(&'.') == &'#')
                    {
                        squares += 1;
                    }
                }
            }
        }
    }
    squares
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
        let sample1: &str = "\
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
";
        assert_eq!(part2(sample1), 6);

        let sample2: &str = "\
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
";
        assert_eq!(part2(sample2), 6);

        let sample3: &str = "\
#.###
.##.#
##.##
.#.#.
.##.#
";
        assert_eq!(part2(sample3), 5);

        let sample4: &str = "\
#######
#######
#######
#######
#######
#######
#######
";
        assert_eq!(part2(sample4), 196);
    }
}
