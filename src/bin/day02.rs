use advent_of_code_2026::io;
use std::collections::HashMap;

const WAYPOINT_PATTERN: &str = "roygbv";

fn part1(input: &str) -> usize {
    let map = build_pattern_map();
    let mut total_distance = 0;
    let mut curr = 'r';
    for c in input.trim_end().chars() {
        total_distance += get_distance(&map, &curr, &c);
        curr = c;
    }
    total_distance
}

fn part2(_input: &str) -> usize {
    0
}

fn build_pattern_map() -> HashMap<char, usize> {
    let mut map = HashMap::new();
    for (i, c) in WAYPOINT_PATTERN.chars().enumerate() {
        map.insert(c, i);
    }
    map
}

fn get_distance(pattern_map: &HashMap<char, usize>, curr: &char, next: &char) -> usize {
    let curr_idx = pattern_map.get(curr).unwrap();
    let next_idx = pattern_map.get(next).unwrap();

    if next_idx > curr_idx {
        return next_idx - curr_idx;
    }

    6 - curr_idx + next_idx
}

fn main() {
    let input = io::read_text("inputs/day02.txt");
    println!("Day 02, part 1: {}", part1(&input));
    println!("Day 02, part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(part1("obbvb"), 16);
        assert_eq!(part1("roygbv"), 11);
        assert_eq!(part1("vbgyor"), 30);
        assert_eq!(part1("vvvvvv"), 35);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2("obbvb"), 0);
    }
}
