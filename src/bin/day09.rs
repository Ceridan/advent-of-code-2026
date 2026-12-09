use advent_of_code_2026::grid::Grid;
use advent_of_code_2026::io;

const PIPES: [char; 6] = ['|', '-', 'F', '7', 'L', 'J'];

const DIRS: [(i64, i64, [char; 3], [char; 3]); 4] = [
    (0, -1, ['-', 'F', 'L'], ['-', '7', 'J']), // left
    (-1, 0, ['|', 'F', '7'], ['|', 'L', 'J']), // top
    (0, 1, ['-', '7', 'J'], ['-', 'F', 'L']),  // right
    (1, 0, ['|', 'L', 'J'], ['|', 'F', '7']),  // bottom
];

fn candidates_for(grid: &Grid<char>, y: i64, x: i64) -> Vec<char> {
    let mut candidates = PIPES.to_vec();

    for (dy, dx, neighbor_connects, self_connects) in DIRS {
        let neighbor = *grid.get(y + dy, x + dx).unwrap_or(&'#');
        if neighbor == '.' {
            continue;
        }
        let must_connect = neighbor_connects.contains(&neighbor);
        candidates.retain(|ch| self_connects.contains(ch) == must_connect);
    }

    candidates
}

fn exits(ch: char) -> [(i64, i64); 2] {
    match ch {
        '|' => [(-1, 0), (1, 0)],
        '-' => [(0, -1), (0, 1)],
        'F' => [(1, 0), (0, 1)],
        '7' => [(1, 0), (0, -1)],
        'L' => [(-1, 0), (0, 1)],
        'J' => [(-1, 0), (0, -1)],
        _ => unreachable!(),
    }
}

fn trace_pipe(grid: &Grid<char>, y: i64, x: i64, dy: i64, dx: i64) -> ((i64, i64), usize) {
    let (mut py, mut px) = (y, x);
    let (mut cy, mut cx) = (y + dy, x + dx);
    let mut steps = 1;

    loop {
        let ch = *grid.get_unwrapped(cy, cx);
        if ch == '.' || (cy, cx) == (y, x) {
            return ((cy, cx), steps);
        }
        let [(dy1, dx1), (dy2, dx2)] = exits(ch);
        let next = if (cy + dy1, cx + dx1) != (py, px) {
            (cy + dy1, cx + dx1)
        } else {
            (cy + dy2, cx + dx2)
        };
        (py, px) = (cy, cx);
        (cy, cx) = next;
        steps += 1;
    }
}

fn closes_small_loop(grid: &Grid<char>, y: i64, x: i64, ch: char, total_pipes: usize) -> bool {
    let [(dy1, dx1), (dy2, dx2)] = exits(ch);
    let (end1, s1) = trace_pipe(grid, y, x, dy1, dx1);
    if end1 == (y, x) {
        return s1 < total_pipes;
    }
    let (end2, s2) = trace_pipe(grid, y, x, dy2, dx2);
    end1 == end2 && s1 + s2 < total_pipes
}

fn find_unknowns(grid: &Grid<char>) -> Vec<(i64, i64)> {
    let mut unknown = Vec::new();
    for y in 0..grid.y_size as i64 {
        for x in 0..grid.x_size as i64 {
            if *grid.get_unwrapped(y, x) == '.' {
                unknown.push((y, x));
            }
        }
    }
    unknown
}

fn count_pipes(grid: &Grid<char>) -> usize {
    let mut count = 0;
    for y in 0..grid.y_size as i64 {
        for x in 0..grid.x_size as i64 {
            if *grid.get_unwrapped(y, x) != '#' {
                count += 1;
            }
        }
    }
    count
}

fn fill_grid(mut grid: Grid<char>, single_circuit: bool) -> Grid<char> {
    let mut unknown = find_unknowns(&grid);
    let total_pipes = count_pipes(&grid);

    loop {
        let mut changed = false;
        unknown.retain(|&(y, x)| {
            let mut candidates = candidates_for(&grid, y, x);
            if single_circuit && candidates.len() > 1 {
                candidates.retain(|&ch| !closes_small_loop(&grid, y, x, ch, total_pipes));
            }
            match candidates.as_slice() {
                [ch] => {
                    grid.set(y, x, *ch);
                    changed = true;
                    false
                }
                _ => true,
            }
        });

        if !changed {
            break;
        }
    }

    grid
}

fn calculate_time(grid: &Grid<char>) -> usize {
    let mut total_time: usize = 0;
    for y in 0..grid.y_size as i64 {
        for x in 0..grid.x_size as i64 {
            let tile = grid.get_unwrapped(y, x);
            let time: usize = match tile {
                '|' => 2,
                '-' => 3,
                'F' => 5,
                '7' => 7,
                'L' => 11,
                'J' => 13,
                _ => 0,
            };
            total_time += time * (1 + (y as usize) + 1000 * (x as usize));
        }
    }
    total_time
}

fn part1(input: &str) -> usize {
    let grid = Grid::from_str(input, std::convert::identity);
    let grid = fill_grid(grid, false);
    calculate_time(&grid)
}

fn part2(input: &str) -> usize {
    let grid = Grid::from_str(input, std::convert::identity);
    let grid = fill_grid(grid, true);
    calculate_time(&grid)
}

fn main() {
    let input = io::read_text("inputs/day09.txt");
    println!("Day 09, part 1: {}", part1(&input));
    println!("Day 09, part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let sample_small: &str = "\
F-7
|#|
L-J
";
        assert_eq!(part1(sample_small), 50104);

        let sample_big: &str = "\
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
";
        assert_eq!(part1(sample_big), 1853455);
    }

    #[test]
    fn test_part2() {
        let sample_small: &str = "\
F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ
";
        assert_eq!(part2(sample_small), 662985);

        let sample_big: &str = "\
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
";
        assert_eq!(part2(sample_big), 2663193);
    }
}
