use std::collections::HashMap;

pub fn main() -> (fn(input: String) -> String, fn(input: String) -> String) {
    (part1, part2)
}

fn part1(input: String) -> String {
    let order: Vec<_> = "roygbv".chars().collect();
    let instructions: Vec<_> = input.chars().collect();
    let mut position: usize;
    let mut distance: u32 = 0;

    for instruction in instructions {
        let old_pos: usize = distance as usize % order.len();
        position = order.iter().position(|c| c == &instruction).unwrap();

        if position > old_pos {
            distance += position as u32 - old_pos as u32;
        } else {
            distance += order.len() as u32 - old_pos as u32 + position as u32;
        }
    }

    distance.to_string()
}

fn calc_distance(from: usize, to: usize) -> u32 {
    let order: Vec<char> = "roygbv".chars().collect();

    if to > from {
        to as u32 - from as u32
    } else {
        order.len() as u32 - from as u32 + to as u32
    }
}

fn part2(input: String) -> String {
    let order: Vec<char> = "roygbv".chars().collect();
    let instructions: Vec<_> = input.chars().collect();
    let mut position: usize = 0;
    let mut distance: u32 = 0;

    let mut total_instructions: usize = 0;
    let mut instruction_count: HashMap<char, usize> = HashMap::new();

    for instruction in instructions {
        total_instructions += 1;
        match instruction_count.clone().get(&instruction) {
            Some(val) => {
                instruction_count.remove(&instruction);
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
            let dist = calc_distance(position, order.iter().position(|o| o == c).unwrap());
            // println!("{} = {}", c, dist);
            if dist > best_instruction_dist {
                // println!("New best!");
                best_instruction = *c;
                best_instruction_dist = dist;
            }
        }

        let new_count = instruction_count.get(&best_instruction).unwrap() - 1;
        instruction_count.remove(&best_instruction);
        if new_count > 0 {
            instruction_count.insert(best_instruction, new_count);
        }
        // println!(
        //     "Taking {} for {} distance",
        //     best_instruction, best_instruction_dist
        // );
        distance += best_instruction_dist;
        position = order.iter().position(|c| c == &best_instruction).unwrap();

        // println!(
        //     "New distance: {}, pos: {}, instructions left: {}",
        //     distance,
        //     position,
        //     total_instructions - 1
        // );

        total_instructions -= 1;
    }

    distance.to_string()
}
