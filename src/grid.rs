use std::collections::HashMap;

pub struct Grid<T> {
    cells: HashMap<(i64, i64), T>,
    pub y_size: usize,
    pub x_size: usize,
}

impl<T> Grid<T> {
    pub fn get(&self, y: i64, x: i64) -> Option<&T> {
        self.cells.get(&(y, x))
    }

    pub fn get_unwrapped(&self, y: i64, x: i64) -> &T {
        self.get(y, x).unwrap()
    }

    pub fn set(&mut self, y: i64, x: i64, val: T) {
        self.cells.insert((y, x), val);
    }

    pub fn from_str(input: &str, cell_fn: impl Fn(char) -> T) -> Self {
        let lines = input.lines().map(str::trim).filter(|line| !line.is_empty());
        let mut cells: HashMap<(i64, i64), T> = HashMap::new();
        let mut y_size = 0;
        let mut x_size = 0;
        for (y, line) in lines.enumerate() {
            y_size += 1;
            x_size = line.chars().count();
            for (x, ch) in line.chars().enumerate() {
                cells.insert((y as i64, x as i64), cell_fn(ch));
            }
        }
        Self {
            cells,
            y_size,
            x_size,
        }
    }
}
