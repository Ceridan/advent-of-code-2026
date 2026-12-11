use advent_of_code_2026::grid::Grid;
use advent_of_code_2026::io;
use std::collections::{HashSet, VecDeque};

type Point = (i64, i64);

struct Robot {
    start: Point,
    finish: Point,
}

fn parse(input: &str) -> Vec<Grid<char>> {
    input
        .trim()
        .split("\n\n")
        .map(str::trim)
        .filter(|grid| !grid.is_empty())
        .map(|grid| Grid::from_str(grid, std::convert::identity))
        .collect()
}

fn search_robots(grid: &Grid<char>) -> Vec<Robot> {
    let mut robots = Vec::new();
    let mut r = (0, 0);
    for x in 0..grid.x_size as i64 {
        for y in 0..grid.y_size as i64 {
            if grid.get_unwrapped(y, x) == &'@' {
                r = (y, x);
                continue;
            }
            if grid.get_unwrapped(y, x) == &'S' {
                robots.push(Robot {
                    start: r,
                    finish: (y, x),
                });
            }
        }
    }
    robots
}

fn find_path(grid: &Grid<char>, robot: Robot) -> usize {
    let mut visited = HashSet::new();
    let mut queue = VecDeque::from([(robot.start, 0)]);
    while let Some((pos, steps)) = queue.pop_front() {
        if pos == robot.finish {
            return steps;
        }
        if !visited.insert(pos) {
            continue;
        }
        let (y, x) = pos;
        for (dy, dx) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
            if grid.get_unwrapped(y + dy, x + dx) != &'#' {
                queue.push_back(((y + dy, x + dx), steps + 1));
            }
        }
    }
    panic!("no path found");
}

fn part1(input: &str) -> usize {
    let grids = parse(input);
    let mut region_total_mult = 1;
    for grid in grids {
        let robots = search_robots(&grid);
        let mut region_total = 0;
        for robot in robots {
            region_total += find_path(&grid, robot);
        }
        region_total_mult *= region_total;
    }
    region_total_mult
}

fn part2(_input: &str) -> usize {
    0
}

fn main() {
    let input = io::read_text("inputs/day10.txt");
    println!("Day 10, part 1: {}", part1(&input));
    println!("Day 10, part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "\
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
";

    #[test]
    fn test_part1() {
        assert_eq!(part1(SAMPLE), 48384);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(SAMPLE), 0);
    }
}
