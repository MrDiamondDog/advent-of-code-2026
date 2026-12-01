use std::collections::HashMap;

use crate::util::input::{parse_int_vec, read_file, split_by};

pub fn main() {
    let input = parse_int_vec(split_by("\n", read_file(1)));

    let mut count: HashMap<i32, usize> = HashMap::new();

    for num in input {
        match count.clone().get(&num) {
            Some(val) => {
                count.remove(&num);
                count.insert(num, val + 1);
            }
            None => {
                count.insert(num, 1);
            }
        };
    }

    let mut sorted_count: Vec<_> = count.into_iter().collect();
    sorted_count.sort_by(|x, y| x.1.cmp(&y.1));

    println!(
        "Part 1 Result: {}",
        sorted_count.pop().unwrap().0
            * sorted_count.pop().unwrap().0
            * sorted_count.pop().unwrap().0,
    );

    println!(
        "Part 2 Result: {}",
        sorted_count.get(0).unwrap().0
            * sorted_count.get(1).unwrap().0
            * sorted_count.get(2).unwrap().0,
    );
}
