use advent_of_code_2026::grid::Grid;
use advent_of_code_2026::io;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};

type Door = (Side, usize);
type DoorGraph = HashMap<Door, HashMap<Door, usize>>;
type SubDoor = (usize, usize, Side, usize);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Side {
    Top,
    Bottom,
    Left,
    Right,
}

struct Room {
    recursive: Grid<char>,
    mundane: Grid<char>,
}

fn parse(input: &str) -> HashMap<char, Room> {
    let mut map = HashMap::new();
    let room_groups: Vec<&str> = input
        .trim()
        .split("\n\n")
        .map(str::trim)
        .filter(|grid| !grid.is_empty())
        .collect();

    for i in (0..room_groups.len()).step_by(3) {
        let name = room_groups[i]
            .split_once(" ")
            .unwrap()
            .1
            .chars()
            .nth(1)
            .unwrap();
        let recursive = Grid::from_str(room_groups[i + 1], std::convert::identity);
        let mundane = Grid::from_str(room_groups[i + 2], std::convert::identity);
        map.insert(name, Room { recursive, mundane });
    }

    map
}

fn search_mundane_paths(grid: &Grid<char>) -> DoorGraph {
    let mut doors: Vec<(Door, (i64, i64))> = Vec::new();
    let y_max = (grid.y_size - 1) as i64;
    let x_max = (grid.x_size - 1) as i64;

    for x in 0..grid.x_size {
        if grid.get(0, x as i64) == Some(&'.') {
            doors.push(((Side::Top, x), (0, x as i64)));
        }
        if grid.get(y_max, x as i64) == Some(&'.') {
            doors.push(((Side::Bottom, x), (y_max, x as i64)));
        }
    }
    for y in 0..grid.y_size {
        if grid.get(y as i64, 0) == Some(&'.') {
            doors.push(((Side::Left, y), (y as i64, 0)));
        }
        if grid.get(y as i64, x_max) == Some(&'.') {
            doors.push(((Side::Right, y), (y as i64, x_max)));
        }
    }

    let mut graph: DoorGraph = HashMap::new();

    for &(start_door, start_pos) in &doors {
        let mut dist: HashMap<(i64, i64), usize> = HashMap::from([(start_pos, 0)]);
        let mut queue = VecDeque::from([(start_pos, 0)]);

        while let Some(((y, x), d)) = queue.pop_front() {
            for (ny, nx) in [(y - 1, x), (y + 1, x), (y, x - 1), (y, x + 1)] {
                if grid.get(ny, nx) == Some(&'.') && !dist.contains_key(&(ny, nx)) {
                    dist.insert((ny, nx), d + 1);
                    queue.push_back(((ny, nx), d + 1));
                }
            }
        }

        let mut edges = HashMap::new();
        for &(other_door, other_pos) in &doors {
            if other_door != start_door
                && let Some(&d) = dist.get(&other_pos)
            {
                edges.insert(other_door, d);
            }
        }

        if !edges.is_empty() {
            graph.insert(start_door, edges);
        }
    }

    graph
}

fn search_recursive_paths(
    template: &Grid<char>,
    prev_graphs: &HashMap<char, DoorGraph>,
    prev_size: usize,
) -> DoorGraph {
    let mut adj: HashMap<SubDoor, Vec<(SubDoor, usize)>> = HashMap::new();
    let mut outer_doors: Vec<(Door, SubDoor)> = Vec::new();
    let y_max = template.y_size - 1;
    let x_max = template.x_size - 1;

    for y in 0..template.y_size {
        for x in 0..template.x_size {
            let ch = template.get_unwrapped(y as i64, x as i64);
            let sub_graph = &prev_graphs[ch];

            for (&(s1, o1), targets) in sub_graph {
                let u = (y, x, s1, o1);
                let entry = adj.entry(u).or_default();
                for (&(s2, o2), &cost) in targets {
                    entry.push(((y, x, s2, o2), cost));
                }

                if y == 0 && s1 == Side::Top {
                    outer_doors.push(((Side::Top, x * prev_size + o1), u));
                }
                if y == y_max && s1 == Side::Bottom {
                    outer_doors.push(((Side::Bottom, x * prev_size + o1), u));
                }
                if x == 0 && s1 == Side::Left {
                    outer_doors.push(((Side::Left, y * prev_size + o1), u));
                }
                if x == x_max && s1 == Side::Right {
                    outer_doors.push(((Side::Right, y * prev_size + o1), u));
                }
            }

            if x < x_max {
                let right_ch = template.get_unwrapped(y as i64, (x + 1) as i64);
                let right_graph = &prev_graphs[right_ch];
                for &(side, offset) in sub_graph.keys() {
                    if side == Side::Right && right_graph.contains_key(&(Side::Left, offset)) {
                        let u = (y, x, Side::Right, offset);
                        let v = (y, x + 1, Side::Left, offset);
                        adj.entry(u).or_default().push((v, 1));
                        adj.entry(v).or_default().push((u, 1));
                    }
                }
            }

            if y < y_max {
                let down_ch = template.get_unwrapped((y + 1) as i64, x as i64);
                let down_graph = &prev_graphs[down_ch];
                for &(side, offset) in sub_graph.keys() {
                    if side == Side::Bottom && down_graph.contains_key(&(Side::Top, offset)) {
                        let u = (y, x, Side::Bottom, offset);
                        let v = (y + 1, x, Side::Top, offset);
                        adj.entry(u).or_default().push((v, 1));
                        adj.entry(v).or_default().push((u, 1));
                    }
                }
            }
        }
    }

    let mut graph: DoorGraph = HashMap::new();

    for &(start_outer, start_sub) in &outer_doors {
        let dist = dijkstra(&adj, start_sub);

        let mut edges = HashMap::new();
        for &(other_outer, other_sub) in &outer_doors {
            if other_outer != start_outer
                && let Some(&d) = dist.get(&other_sub)
            {
                edges.insert(other_outer, d);
            }
        }

        if !edges.is_empty() {
            graph.insert(start_outer, edges);
        }
    }

    graph
}

fn dijkstra(
    adj: &HashMap<SubDoor, Vec<(SubDoor, usize)>>,
    start: SubDoor,
) -> HashMap<SubDoor, usize> {
    let mut dist = HashMap::from([(start, 0)]);
    let mut heap = BinaryHeap::from([Reverse((0, start))]);

    while let Some(Reverse((d, u))) = heap.pop() {
        if d > dist[&u] {
            continue;
        }
        if let Some(neighbors) = adj.get(&u) {
            for &(v, w) in neighbors {
                let nd = d + w;
                if nd < *dist.get(&v).unwrap_or(&usize::MAX) {
                    dist.insert(v, nd);
                    heap.push(Reverse((nd, v)));
                }
            }
        }
    }

    dist
}

fn part1(input: &str, room: char) -> usize {
    let rooms = parse(input);
    let mut graphs: HashMap<char, DoorGraph> = rooms
        .iter()
        .map(|(&ch, r)| (ch, search_mundane_paths(&r.mundane)))
        .collect();
    let mut prev_size = rooms[&room].mundane.x_size;
    let scale = rooms[&room].recursive.x_size;

    for _ in 0..9 {
        graphs = rooms
            .iter()
            .map(|(&ch, r)| (ch, search_recursive_paths(&r.recursive, &graphs, prev_size)))
            .collect();
        prev_size *= scale;
    }

    graphs[&room]
        .iter()
        .filter(|&(&(side, _), _)| side == Side::Left)
        .flat_map(|(_, targets)| targets.iter())
        .filter(|&(&(side, _), _)| side == Side::Right)
        .map(|(_, &steps)| steps)
        .min()
        .unwrap()
}

fn main() {
    let input = io::read_text("inputs/day12.txt");
    println!("Day 12, part 1: {}", part1(&input, 'T'));
    println!("Day 12, part 2: -");
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "\
Room \"T\":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room \"t\":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room \"9\":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room \"2\":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##
";

    #[test]
    fn test_part1() {
        assert_eq!(part1(SAMPLE, 'T'), 19472200);
    }
}
