use advent_of_code_2026::grid::Grid;
use advent_of_code_2026::io;

const PIPES: [char; 6] = ['|', '-', 'F', '7', 'L', 'J'];

// (dy, dx, neighbor shapes pointing toward us, our shapes pointing toward neighbor)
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

fn fill_grid(mut grid: Grid<char>) -> Grid<char> {
    let mut unknown = find_unknowns(&grid);

    loop {
        let mut solved = Vec::new();
        unknown.retain(|&(y, x)| match candidates_for(&grid, y, x).as_slice() {
            [ch] => {
                solved.push((y, x, *ch));
                false
            }
            _ => true,
        });

        if solved.is_empty() {
            break;
        }

        for (y, x, ch) in solved {
            grid.set(y, x, ch);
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
    let grid = fill_grid(grid);
    calculate_time(&grid)
}

fn part2(_input: &str) -> usize {
    0
}

fn main() {
    let input = io::read_text("inputs/day09.txt");
    println!("Day 09, part 1: {}", part1(&input));
    println!("Day 09, part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_SMALL: &str = "\
F-7
|#|
L-J
";

    const SAMPLE_BIG: &str = "\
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
    #[test]
    fn test_part1() {
        assert_eq!(part1(SAMPLE_SMALL), 50104);
        assert_eq!(part1(SAMPLE_BIG), 1853455);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(SAMPLE_BIG), 0);
    }
}
