use colored::{ColoredString, Colorize};
use std::{env, fs, time::Instant};

use crate::util::input::{read_input, split_by};

mod days;
pub mod util;

fn test_day(day: usize, parts: (fn(String) -> String, fn(String) -> String)) {
    let input_str = read_input(day + 1);

    let mut example_input_answers: Vec<(String, String)> = Vec::new();
    let example_inputs: Vec<String> = fs::read_to_string(format!("./days/{}-example.txt", day + 1))
        .expect(&format!(
            "Example input file for day {} does not exist!",
            day + 1
        ))
        .trim()
        .to_string()
        .split("\n---\n")
        .map(|s| {
            let mut split: Vec<_> = s.split("\n").collect();
            let ans_2 = split
                .pop()
                .expect("Could not find example answer")
                .to_string();
            let ans_1 = split
                .pop()
                .expect("Could not find example answer")
                .to_string();
            example_input_answers.push((ans_1, ans_2));
            split.join("\n")
        })
        .collect();

    let examples_only = env::args()
        .collect::<Vec<String>>()
        .contains(&"--examples".to_string());

    println!(
        "{} {}",
        "Day".bold(),
        (day + 1).to_string().bright_yellow().bold()
    );

    let start_p1 = Instant::now();
    let part1 = if examples_only {
        "".to_string()
    } else {
        (parts.0)(input_str.clone())
    };
    let end_p1 = Instant::now();

    let start_p2 = Instant::now();
    let part2 = if examples_only {
        "".to_string()
    } else {
        (parts.1)(input_str.clone())
    };
    let end_p2 = Instant::now();

    let elapsed_p1 = end_p1.duration_since(start_p1).as_secs_f64();
    let elapsed_p2 = end_p2.duration_since(start_p2).as_secs_f64();

    if !examples_only {
        println!(
            "{} Total Elapsed {} {:.5}{}",
            "├".black(),
            "-".black(),
            ((elapsed_p1 + elapsed_p2) * 1000.0).to_string().yellow(),
            "ms".black()
        );

        println!(
            "{} Part 1 {} {:.5}{}",
            "│ ├".black(),
            "-".black(),
            (elapsed_p1 * 1000.0).to_string().yellow(),
            "ms".black()
        );
        println!(
            "{} Part 2 {} {:.5}{}",
            "│ └".black(),
            "-".black(),
            (elapsed_p2 * 1000.0).to_string().yellow(),
            "ms".black()
        );
    }

    println!("{} Part 1", "├".black());

    let mut example_part1_outputs: Vec<String> = Vec::new();
    for example_input in example_inputs.clone() {
        example_part1_outputs.push((parts.0)(example_input));
    }

    let example_part1_passed = example_part1_outputs
        .iter()
        .zip(example_input_answers.iter().map(|a| &a.0))
        .filter(|&(a, b)| a == b)
        .count()
        == example_part1_outputs.len();

    print!(
        "{} Example Tests {} {}",
        "│ ├".black(),
        "-".black(),
        if example_part1_passed {
            "PASSED\n".green().bold()
        } else {
            format!("{} {}", "FAILED".red().bold(), {
                let mut str: String = "".to_string();
                let mut i = 0;
                for (output, expected) in example_part1_outputs
                    .iter()
                    .zip(example_input_answers.iter().map(|a| &a.0))
                {
                    let tree_char = if i == example_part1_outputs.len() - 1 {
                        "│ │ └".black()
                    } else {
                        "│ │ ├".black()
                    };
                    if output != expected {
                        str += &format!(
                            "\n{} Test {}: {}, expected {}",
                            tree_char,
                            i + 1,
                            output.to_string().red(),
                            expected.to_string().yellow()
                        )
                    }

                    i += 1;
                }
                str += "\n";
                str
            })
            .into()
        }
    );

    if !examples_only {
        println!(
            "{} Solution {} {}",
            "│ └".black(),
            "-".black(),
            part1.bright_yellow().bold()
        );
    }

    println!("{} Part 2", "└".black());

    let mut example_part2_outputs: Vec<String> = Vec::new();
    for example_input in example_inputs {
        example_part2_outputs.push((parts.1)(example_input));
    }

    let example_part2_passed = example_part2_outputs
        .iter()
        .zip(example_input_answers.iter().map(|a| &a.1))
        .filter(|&(a, b)| a == b)
        .count()
        == example_part2_outputs.len();

    print!(
        "{} Example Tests {} {}",
        "  ├".black(),
        "-".black(),
        if example_part2_passed {
            "PASSED\n".green().bold()
        } else {
            format!("{} {}", "FAILED".red().bold(), {
                let mut str: String = "".to_string();
                let mut i = 0;
                for (output, expected) in example_part2_outputs
                    .iter()
                    .zip(example_input_answers.iter().map(|a| &a.1))
                {
                    let tree_char = if i == example_part2_outputs.len() - 1 {
                        "  │ └".black()
                    } else {
                        "  │ ├".black()
                    };
                    if output != expected {
                        str += &format!(
                            "\n{} Test {}: {}, expected {}",
                            tree_char,
                            i + 1,
                            output.to_string().red(),
                            expected.to_string().yellow()
                        )
                    }

                    i += 1;
                }
                str += "\n";
                str
            })
            .into()
        }
    );

    if !examples_only {
        println!(
            "{} Solution {} {}",
            "  └".black(),
            "-".black(),
            part2.bright_yellow().bold()
        );
    }
}

fn main() {
    let days: Vec<fn() -> (fn(String) -> String, fn(String) -> String)> = vec![
        days::day1::main,
        days::day2::main,
        days::day3::main,
        // days::day4::main,
        // days::day5::main,
        // days::day6::main,
        // days::day7::main,
        // days::day8::main,
        // days::day9::main,
        // days::day10::main,
        // days::day11::main,
        // days::day12::main,
    ];

    print!("\n           ");
    util::output::print_jolly("Advent of Code 2026");

    if env::args().any(|arg| arg == "--day") {
        let index = env::args().position(|arg| arg == "--day").unwrap();
        let day = env::args()
            .collect::<Vec<String>>()
            .get(index + 1)
            .expect("Missing day value")
            .parse::<usize>()
            .expect("Day value not a number");

        if day > days.len() || day <= 0 {
            panic!("Day value outside range")
        }

        util::output::divider(10);
        test_day(day - 1, days[day - 1]());
        util::output::divider(10);
        return;
    }

    let mut i = 0;
    for day in days {
        util::output::divider(10);
        test_day(i, day());
        i += 1;
    }

    util::output::divider(10);
}
