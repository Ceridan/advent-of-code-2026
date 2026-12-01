use advent_of_code_2026::io;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};
use std::convert::identity;

const TOP_K: usize = 3;

fn part1(input: &str) -> i64 {
    let ids = io::parse_ints(input);
    calculate_top_k_product(&ids, TOP_K, identity)
}

fn part2(input: &str) -> i64 {
    let ids = io::parse_ints(input);
    calculate_top_k_product(&ids, TOP_K, Reverse)
}

fn calculate_top_k_product<K: Ord>(ids: &[i64], k: usize, key_fn: impl Fn(usize) -> K) -> i64 {
    let mut freq: HashMap<i64, usize> = HashMap::new();
    for &id in ids {
        *freq.entry(id).or_default() += 1;
    }

    let mut heap: BinaryHeap<(K, i64)> = freq
        .into_iter()
        .map(|(id, times)| (key_fn(times), id))
        .collect();

    let mut product = 1;
    for _ in 0..k {
        let (_, id) = heap.pop().unwrap();
        product *= id;
    }
    product
}

fn main() {
    let input = io::read_text("inputs/day01.txt");
    println!("Day 01, part 1: {}", part1(&input));
    println!("Day 01, part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";

    #[test]
    fn test_part1() {
        assert_eq!(part1(SAMPLE), 186276);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(SAMPLE), 193050);
    }
}
