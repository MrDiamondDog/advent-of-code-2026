use std::collections::HashMap;

use crate::util::input::*;

pub fn main() -> (fn(input: String) -> String, fn(input: String) -> String) {
    (part1, part2)
}

fn part1(input: String) -> String {
    let nums = parse_int_vec(split_by("\n", input));

    let mut count: HashMap<i32, usize> = HashMap::new();

    for num in nums {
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

    (sorted_count.pop().unwrap().0 * sorted_count.pop().unwrap().0 * sorted_count.pop().unwrap().0)
        .to_string()
}

fn part2(input: String) -> String {
    let nums = parse_int_vec(split_by("\n", input));

    let mut count: HashMap<i32, usize> = HashMap::new();

    for num in nums {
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

    (sorted_count.get(0).unwrap().0
        * sorted_count.get(1).unwrap().0
        * sorted_count.get(2).unwrap().0)
        .to_string()
}
