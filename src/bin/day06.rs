use advent_of_code_2026::io;
use advent_of_code_2026::point2d::Point2D;
use std::collections::{HashMap, HashSet, VecDeque};

fn part1(input: &str) -> usize {
    let grid = parse_grid(input);
    let max_steps = grid.len().isqrt() - 1;
    let corner = find_corner(&grid);
    find_center(&grid, corner, max_steps)
}

fn part2(input: &str, coords: &HashMap<usize, Point2D>, target: usize) -> Point2D {
    let grid = parse_grid(input);
    find_target(&grid, coords, target)
}

fn find_target(
    grid: &HashMap<usize, Vec<usize>>,
    coords: &HashMap<usize, Point2D>,
    target: usize,
) -> Point2D {
    let step = step_size(grid, coords);
    let mut candidates = search_candidates(grid, coords, target, step);

    for &id in grid.keys() {
        if candidates.len() == 1 {
            break;
        }
        if coords.contains_key(&id) {
            continue;
        }
        let id_candidates = search_candidates(grid, coords, id, step);
        if let [p] = id_candidates.as_slice() {
            let d = find_distance(grid, id, target) * step;
            candidates.retain(|m| m.manhattan_distance(*p) == d);
        }
    }

    let [target_point] = candidates.as_slice() else {
        panic!("expected unique target coords, candidate = {candidates:?}");
    };
    *target_point
}

fn search_candidates(
    grid: &HashMap<usize, Vec<usize>>,
    coords: &HashMap<usize, Point2D>,
    target: usize,
    step: usize,
) -> Vec<Point2D> {
    let mut coord_iter = coords.iter();
    let (&u0, &p0) = coord_iter.next().unwrap();
    let d0 = find_distance(grid, u0, target);

    let mut candidates = HashSet::new();
    for dx in 0..=d0 {
        let dy = d0 - dx;
        for (sx, sy) in [(-1, -1), (-1, 1), (1, -1), (1, 1)] {
            candidates.insert(Point2D {
                x: p0.x + sx * (dx * step) as i64,
                y: p0.y + sy * (dy * step) as i64,
            });
        }
    }
    for (&u, &p) in coord_iter {
        let d = find_distance(grid, u, target) * step;
        candidates.retain(|pt| pt.manhattan_distance(p) == d);
    }
    candidates.into_iter().collect()
}

fn step_size(grid: &HashMap<usize, Vec<usize>>, coords: &HashMap<usize, Point2D>) -> usize {
    let mut iter = coords.iter();
    let (&u1, &p1) = iter.next().unwrap();
    let (&u2, &p2) = iter.next().unwrap();
    let dist = find_distance(grid, u1, u2);
    p1.manhattan_distance(p2) / dist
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
        for &v in &grid[&u] {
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

fn find_distance(grid: &HashMap<usize, Vec<usize>>, start: usize, finish: usize) -> usize {
    let mut visited: HashSet<usize> = HashSet::from([start]);
    let mut queue = VecDeque::from([(start, 0)]);
    while let Some((u, d)) = queue.pop_front() {
        if u == finish {
            return d;
        }

        for &v in &grid[&u] {
            if visited.insert(v) {
                queue.push_back((v, d + 1));
            }
        }
    }
    panic!("path not found");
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
    println!(
        "Day 06, part 2: {}",
        part2(
            &input,
            &HashMap::from([
                (1, Point2D { x: 47, y: 30 }),
                (2, Point2D { x: 29, y: 59 }),
                (3, Point2D { x: 56, y: 35 }),
            ]),
            2026
        )
    );
}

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
        let coords: HashMap<usize, Point2D> = HashMap::from([
            (1, Point2D { x: 11, y: 20 }),
            (2, Point2D { x: 10, y: 22 }),
            (3, Point2D { x: 12, y: 20 }),
        ]);
        assert_eq!(part2(SAMPLE, &coords, 7), Point2D { x: 12, y: 22 });
    }
}
