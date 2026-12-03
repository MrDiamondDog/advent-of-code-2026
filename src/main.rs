use colored::Colorize;
use std::{env, fs, time::Instant};

use crate::util::input::{read_input, split_by};

mod days;
pub mod util;

fn test_day(day: usize, parts: (fn(String) -> String, fn(String) -> String)) {
    let input_str = read_input(day + 1);

    let mut example_input = fs::read_to_string(format!("./days/{}-example.txt", day + 1))
        .expect(&format!(
            "Example input file for day {} does not exist!",
            day + 1
        ))
        .trim()
        .to_string();

    let mut example_lines = split_by("\n", example_input.clone());
    let example_answer_part2 = example_lines
        .pop()
        .expect("Could not pop last line of example input");
    let example_answer_part1 = example_lines
        .pop()
        .expect("Could not pop last line of example input");
    example_input = example_lines.join("\n");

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

    let example_part1 = (parts.0)(example_input.clone());
    let example_part1_passed = example_part1 == example_answer_part1;

    println!(
        "{} Example {} {}",
        "│ ├".black(),
        "-".black(),
        if example_part1_passed {
            "PASS".green().bold()
        } else {
            format!(
                "{} {} Expected {}, got {}",
                "FAIL".red().bold(),
                "-".black(),
                example_answer_part1.to_string().yellow(),
                example_part1.to_string().yellow()
            )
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

    let example_part2 = (parts.1)(example_input.clone());
    let example_part2_passed = example_part2 == example_answer_part2;

    println!(
        "{} Example {} {}",
        "  ├".black(),
        "-".black(),
        if example_part2_passed {
            "PASS".green().bold()
        } else {
            format!(
                "{} - Expected {}, got {}",
                "FAIL".red().bold(),
                example_answer_part2.to_string().yellow(),
                example_part2.to_string().yellow()
            )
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
