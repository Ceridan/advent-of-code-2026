use advent_of_code_2026::io;
use std::collections::{HashMap, VecDeque};

fn part1(input: &str) -> usize {
    let grid = parse_grid(input);
    let max_steps = grid.len().isqrt() - 1;
    let corner = find_corner(&grid);
    find_center(&grid, corner, max_steps)
}

fn part2(_input: &str) -> usize {
    0
}

fn find_corner(grid: &HashMap<usize, Vec<usize>>) -> usize {
    grid.iter()
        .find(|(_, v)| v.len() == 2)
        .map(|(&k, _)| k)
        .unwrap()
}

fn find_center(grid: &HashMap<usize, Vec<usize>>, corner: usize, max_steps: usize) -> usize {
    let mut dist: HashMap<usize, usize> = HashMap::from([(corner, 0)]);
    let mut path: HashMap<usize, u128> = HashMap::from([(corner, 1)]);
    let mut queue = VecDeque::from([corner]);
    while let Some(u) = queue.pop_front() {
        let d = dist[&u];
        if d == max_steps {
            continue;
        }

        let p = path[&u];
        for &v in grid.get(&u).unwrap() {
            match dist.get(&v) {
                None => {
                    dist.insert(v, d + 1);
                    path.insert(v, p);
                    queue.push_back(v);
                }
                Some(&vd) if vd == d + 1 => {
                    *path.entry(v).or_default() += p;
                }
                _ => {}
            }
        }
    }

    dist.into_iter()
        .filter(|&(_, d)| d == max_steps)
        .max_by_key(|&(u, _)| path[&u])
        .map(|(u, _)| u)
        .unwrap()
}

fn parse_grid(input: &str) -> HashMap<usize, Vec<usize>> {
    let mut grid: HashMap<usize, Vec<usize>> = HashMap::new();
    let instructions = io::parse_lines(input);
    for instr in instructions {
        let (l, rs) = instr.split_once('-').unwrap();
        let l_num = l.parse().unwrap();
        for r in rs.split(',') {
            let r_num = r.parse().unwrap();
            grid.entry(l_num).or_default().push(r_num);
            grid.entry(r_num).or_default().push(l_num);
        }
    }
    grid
}

fn main() {
    let input = io::read_text("inputs/day06.txt");
    println!("Day 06, part 1: {}", part1(&input));
    println!("Day 06, part 2: {}", part2(&input));
}

//1486 - too low

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
";

    #[test]
    fn test_part1() {
        assert_eq!(part1(SAMPLE), 6);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(SAMPLE), 0);
    }
}
