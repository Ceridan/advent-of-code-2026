use advent_of_code_2026::{io, point2d::Point2D};
use nalgebra::{DMatrix, DVector};
use std::collections::HashMap;

const EPS: f64 = 1e-9;

struct Equation {
    terms: Vec<(usize, f64)>,
    rhs: Point2D,
}

fn part1(input: &str) -> Point2D {
    let (ids, eqs) = parse(input);
    solve_gauss(&eqs, ids.len(), ids["SHOVEL"])
}

fn part2(input: &str) -> Point2D {
    let (ids, eqs) = parse(input);
    solve_gauss(&eqs, ids.len(), ids["X"])
}

fn parse(input: &str) -> (HashMap<String, usize>, Vec<Equation>) {
    let mut ids = HashMap::new();
    let mut id_of = |s: &str| {
        let next = ids.len();
        *ids.entry(s.to_string()).or_insert(next)
    };

    let eqs = io::parse_lines(input)
        .into_iter()
        .map(
            |line| match line.split_whitespace().collect::<Vec<_>>().as_slice() {
                [id, "is", "at", p] => Equation {
                    terms: vec![(id_of(id), 1.0)],
                    rhs: Point2D::parse(p),
                },
                [id, "is", d, "from", from] => Equation {
                    terms: vec![(id_of(id), 1.0), (id_of(from), -1.0)],
                    rhs: Point2D::parse(d),
                },
                [id, "is", "between", a, "and", b] => Equation {
                    terms: vec![(id_of(id), 2.0), (id_of(a), -1.0), (id_of(b), -1.0)],
                    rhs: Point2D { x: 0, y: 0 },
                },
                _ => panic!("unexpected instruction: {line}"),
            },
        )
        .collect();

    (ids, eqs)
}

fn solve_gauss(eqs: &[Equation], num_vars: usize, target_col: usize) -> Point2D {
    let mut a = DMatrix::zeros(eqs.len(), num_vars);
    let mut bx = DVector::zeros(eqs.len());
    let mut by = DVector::zeros(eqs.len());

    for (row, eq) in eqs.iter().enumerate() {
        for &(col, coeff) in &eq.terms {
            a[(row, col)] += coeff;
        }
        bx[row] = eq.rhs.x as f64;
        by[row] = eq.rhs.y as f64;
    }

    let svd = a.svd(true, true);
    Point2D {
        x: svd.solve(&bx, EPS).unwrap()[target_col].round() as i64,
        y: svd.solve(&by, EPS).unwrap()[target_col].round() as i64,
    }
}

fn main() {
    let input = io::read_text("inputs/day07.txt");
    println!("Day 07, part 1: {}", part1(&input));
    println!("Day 07, part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
";

    #[test]
    fn test_part1() {
        assert_eq!(part1(SAMPLE), Point2D { x: 10185, y: 13797 });
    }
}
