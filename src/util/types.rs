use std::fmt::{Debug, Display};

#[derive(Clone, Debug)]
pub struct GridElement<T: Display>(pub T);

impl<T: Display> std::fmt::Display for GridElement<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Clone, Debug)]
pub struct Grid<T: Clone + Display> {
    pub size_x: usize,
    pub size_y: usize,

    data: Vec<Vec<T>>,
}

impl<T: Clone + Display + Debug> Grid<T> {
    pub fn new(size: (usize, usize)) -> Grid<T> {
        let mut vec: Vec<Vec<T>> = Vec::new();

        for _x in 0..size.0 {
            vec.push(Vec::new());
        }

        Grid {
            size_x: size.0,
            size_y: size.1,
            data: vec,
        }
    }

    pub fn size(&self) -> (usize, usize) {
        (self.size_x, self.size_y)
    }

    pub fn get(&self, x: usize, y: usize) -> Option<T> {
        if x >= self.data.len() || y >= self.data[x].len() {
            None
        } else {
            Some(self.data[x][y].clone())
        }
    }

    pub fn set(&mut self, val: T, x: usize, y: usize) {
        if y >= self.data[x].len() {
            self.data[x].push(val);
        } else {
            self.data[x][y] = val;
        }
    }

    pub fn to_string(&self) -> String {
        let mut output: String = "".to_string();

        for y in 0..self.size_y {
            for x in 0..self.size_x {
                output += "| ";
                output += &self.get(x, y).unwrap().to_string();
                output += " "
            }
            output += "|\n";
        }

        output
    }
}
