use std::collections::{BTreeMap, HashMap};

pub fn main() -> (fn(input: String) -> String, fn(input: String) -> String) {
    (part1, part2)
}

fn instruction_index(instruction: char) -> u32 {
    match instruction {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("invalid instruction"),
    }
}

fn part1(input: String) -> String {
    let instructions = input.chars();
    let mut position: u32;
    let mut distance: u32 = 0;

    for instruction in instructions {
        let old_pos: u32 = distance % 6;
        position = instruction_index(instruction);

        if position > old_pos {
            distance += position - old_pos;
        } else {
            distance += 6 - old_pos + position;
        }
    }

    distance.to_string()
}

fn calc_distance(from: u32, to: u32) -> u32 {
    if to > from { to - from } else { 6 - from + to }
}

fn part2(input: String) -> String {
    let instructions: Vec<_> = input.chars().collect();
    let mut position: u32 = 0;
    let mut distance: u32 = 0;

    let mut total_instructions: u32 = 0;
    let mut instruction_count: HashMap<char, usize> = HashMap::new();

    for instruction in instructions {
        total_instructions += 1;
        match instruction_count.get(&instruction) {
            Some(val) => {
                instruction_count.insert(instruction, val + 1);
            }
            None => {
                instruction_count.insert(instruction, 1);
            }
        };
    }

    while total_instructions > 0 {
        let mut best_instruction: char = 'r';
        let mut best_instruction_dist: u32 = 0;

        for c in instruction_count.keys() {
            let dist = calc_distance(position, instruction_index(*c));
            if dist > best_instruction_dist {
                best_instruction = *c;
                best_instruction_dist = dist;
            }
            if best_instruction_dist >= 6 {
                break;
            }
        }

        let new_count = instruction_count.get(&best_instruction).unwrap() - 1;
        if new_count <= 0 {
            instruction_count.remove(&best_instruction);
        } else {
            instruction_count.insert(best_instruction, new_count);
        }

        distance += best_instruction_dist;
        position = instruction_index(best_instruction);

        total_instructions -= 1;
    }

    distance.to_string()
}
