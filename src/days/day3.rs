// use colored::Colorize;

use crate::util::{
    input::split_by,
    types::{Grid, GridElement},
};

pub fn main() -> (fn(input: String) -> String, fn(input: String) -> String) {
    (part1, part2)
}

fn part1(input: String) -> String {
    let lines = split_by("\n", input);
    let mut grid: Grid<GridElement<bool>> = Grid::new((lines[0].len(), lines.len()));
    let mut square_count = 0;

    let mut y = 0;
    for line in lines {
        let mut x = 0;
        for char in line.chars() {
            grid.set(GridElement(char == '#'), x, y);
            x += 1;
        }
        y += 1;
    }

    for x in 0..grid.size_x {
        for y in 0..grid.size_y {
            if !grid.get(x, y).unwrap().0 {
                continue;
            }

            let mut far_x = x;
            while far_x < grid.size_x {
                far_x += 1;
                if !grid.get(far_x, y).unwrap_or(GridElement(false)).0 {
                    continue;
                }

                let dist = far_x - x;
                let far_y = y + dist;

                if !grid.get(far_x, far_y).unwrap_or(GridElement(false)).0
                    || !grid.get(x, far_y).unwrap_or(GridElement(false)).0
                    || !grid.get(far_x, y).unwrap_or(GridElement(false)).0
                {
                    continue;
                }

                square_count += 1;
            }
        }
    }

    square_count.to_string()
}

fn part2(input: String) -> String {
    let lines = split_by("\n", input);
    let mut grid: Grid<GridElement<bool>> = Grid::new((lines[0].len(), lines.len()));
    let mut squares: Vec<Vec<(i32, i32)>> = Vec::new();

    let mut y = 0;
    for line in lines {
        let mut x = 0;
        for char in line.chars() {
            grid.set(GridElement(char == '#'), x, y);
            x += 1;
        }
        y += 1;
    }

    for y in 0..grid.size_y {
        for x in 0..grid.size_x {
            if !grid.get(x, y).unwrap().0 {
                continue;
            }

            for far_y in y..grid.size_y {
                for far_x in 0..grid.size_x {
                    if far_x <= x && y == far_y {
                        continue;
                    }
                    if !grid.get(far_x, far_y).unwrap().0 {
                        continue;
                    }

                    let corner_1: (i32, i32) = (x as i32, y as i32);
                    let corner_2: (i32, i32) = (far_x as i32, far_y as i32);
                    let diff: (i32, i32) = (
                        (far_x as i32 - x as i32) as i32,
                        (far_y as i32 - y as i32) as i32,
                    );
                    let corner_3: (i32, i32) = (corner_2.0 + -diff.1, corner_2.1 + diff.0);
                    let corner_4: (i32, i32) = (corner_1.0 + -diff.1, corner_1.1 + diff.0);

                    if grid
                        .get(corner_3.0 as usize, corner_3.1 as usize)
                        .unwrap_or(GridElement(false))
                        .0
                        && grid
                            .get(corner_4.0 as usize, corner_4.1 as usize)
                            .unwrap_or(GridElement(false))
                            .0
                    {
                        let vec = vec![corner_1, corner_2, corner_3, corner_4];
                        // for test_y in 0..grid.size_y {
                        //     for test_x in 0..grid.size_x {
                        //         if grid.get(test_x, test_y).unwrap().0 {
                        //             if vec.contains(&(test_x as i32, test_y as i32)) {
                        //                 print!("{}", "#".red());
                        //             } else {
                        //                 print!("{}", "#");
                        //             }
                        //         } else {
                        //             print!("{}", ".");
                        //         }
                        //     }
                        //     println!();
                        // }
                        // println!();
                        if squares.iter().any(|square| {
                            square.contains(&corner_1)
                                && square.contains(&corner_2)
                                && square.contains(&corner_3)
                                && square.contains(&corner_4)
                        }) {
                            continue;
                        }

                        squares.push(vec);
                        continue;
                    }
                }
            }
        }
    }

    squares.len().to_string()
}
