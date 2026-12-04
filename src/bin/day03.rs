use advent_of_code_2026::grid::Grid;
use advent_of_code_2026::io;
use std::collections::HashSet;

fn part1(input: &str) -> usize {
    let grid = Grid::from_str(input, std::convert::identity);
    let set = build_set(&grid);
    count_squares(&set, true)
}

fn part2(input: &str) -> usize {
    let grid = Grid::from_str(input, std::convert::identity);
    let set = build_set(&grid);
    count_squares(&set, false)
}

fn build_set(grid: &Grid<char>) -> HashSet<(i64, i64)> {
    let mut set = HashSet::new();

    for y in 0..grid.y_size as i64 {
        for x in 0..grid.x_size as i64 {
            if grid.get_unwrapped(y, x) == &'.' {
                continue;
            }
            set.insert((y, x));
        }
    }
    set
}

fn count_squares(set: &HashSet<(i64, i64)>, is_single_row_limit: bool) -> usize {
    let mut squares = 0;
    for (y1, x1) in set {
        for (y2, x2) in set {
            if (y1 > y2) || (x1 >= x2) {
                continue;
            }
            if is_single_row_limit && (y2 > y1) {
                continue;
            }

            let (dy, dx) = (y2 - y1, x2 - x1);
            if set.contains(&(y1 + dx, x1 - dy)) && set.contains(&(y2 + dx, x2 - dy)) {
                squares += 1;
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
