use advent_of_code_2026::io;
use std::collections::HashMap;

const WAYPOINT_PATTERN: &str = "roygbv";

fn part1(input: &str) -> usize {
    let map = build_pattern_map();
    let mut total_distance = 0;
    let mut curr = 'r';
    for c in input.trim_end().chars() {
        total_distance += distance(&map, curr, c);
        curr = c;
    }
    total_distance
}

fn part2(input: &str) -> usize {
    let map = build_pattern_map();
    let freq = calculate_frequency(input);
    let pattern_length = WAYPOINT_PATTERN.len();
    let mut total_distance = 0;
    let mut curr = 'r';
    let mut next = 'r';
    for _ in 0..pattern_length {
        let k = freq.get(&next).copied().unwrap_or_default();
        if k > 0 {
            total_distance += distance(&map, curr, next) + (k - 1) * pattern_length;
            curr = next;
        }
        next = next_waypoint(&map, next);
    }
    total_distance
}

fn build_pattern_map() -> HashMap<char, usize> {
    WAYPOINT_PATTERN
        .chars()
        .enumerate()
        .map(|(i, c)| (c, i))
        .collect()
}

fn next_waypoint(pattern_map: &HashMap<char, usize>, curr: char) -> char {
    let curr_idx = pattern_map.get(&curr).unwrap();
    let next_idx = if *curr_idx > 0 {
        *curr_idx - 1
    } else {
        WAYPOINT_PATTERN.len() - 1
    };
    WAYPOINT_PATTERN.as_bytes()[next_idx] as char
}

fn calculate_frequency(program: &str) -> HashMap<char, usize> {
    let mut freq: HashMap<char, usize> = HashMap::new();
    for c in program.trim_end().chars() {
        *freq.entry(c).or_default() += 1;
    }
    freq
}

fn distance(pattern_map: &HashMap<char, usize>, curr: char, next: char) -> usize {
    let curr_idx = pattern_map.get(&curr).unwrap();
    let next_idx = pattern_map.get(&next).unwrap();

    if next_idx > curr_idx {
        next_idx - curr_idx
    } else {
        WAYPOINT_PATTERN.len() - curr_idx + next_idx
    }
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
        assert_eq!(part2("rybryb"), 32);
        assert_eq!(part2("vrvbvg"), 33);
        assert_eq!(part2("groovyyoyo"), 55);
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }
}
