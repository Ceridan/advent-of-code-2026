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

fn part2(input: &str) -> usize {
    let grid = Grid::from_str(input, |ch| ch);
    let mut squares: usize = 0;
    for y in 0..grid.y_size as i64 {
        for x in 0..grid.x_size as i64 {
            if grid.get_unwrapped(y, x) == &'.' {
                continue;
            }
            for ys in y..grid.x_size as i64 {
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
