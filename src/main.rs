use colored::Colorize;
use std::{fs, time::Instant};

use crate::util::input::{read_input, split_by};

mod days;
pub mod util;

fn main() {
    let days: Vec<fn() -> (fn(String) -> String, fn(String) -> String)> = vec![
        days::day1::main,
        // days::day2::main,
        // days::day3::main,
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

    let mut i = 0;
    for day in days {
        let input = fs::read(format!("./days/{}.txt", i + 1))
            .expect(&format!("Input file for day {} does not exist!", i + 1));
        let input_str = read_input(i + 1);

        let mut example_input = fs::read_to_string(format!("./days/{}-example.txt", i + 1)).expect(
            &format!("Example input file for day {} does not exist!", i + 1),
        );

        let mut example_lines = split_by("\n", example_input.clone());
        let example_answer_part2 = example_lines
            .pop()
            .expect("Could not pop last line of example input");
        let example_answer_part1 = example_lines
            .pop()
            .expect("Could not pop last line of example input");
        example_input = example_lines.join("\n");

        util::output::divider(10);
        println!(
            "{} {}",
            "Day".bold(),
            (i + 1).to_string().bright_yellow().bold()
        );

        let example_part1 = (day().0)(example_input.clone()) == example_answer_part1;
        let example_part2 = (day().1)(example_input.clone()) == example_answer_part2;

        let start_1 = Instant::now();
        let part1 = (day().0)(input_str.clone());
        let end_1 = Instant::now();

        let start_2 = Instant::now();
        let part2 = (day().1)(input_str.clone());
        let end_2 = Instant::now();

        let elapsed_1 = end_1.duration_since(start_1).as_secs_f64();
        let elapsed_2 = end_2.duration_since(start_2).as_secs_f64();

        println!(
            "{} Part 1 {} {}",
            "=>".black(),
            "-".black(),
            part1.bright_yellow().bold()
        );
        println!(
            "{} Example {} {}",
            "==>".black(),
            "-".black(),
            if example_part1 {
                "PASS".green().bold()
            } else {
                "FAIL".red().bold()
            }
        );

        println!(
            "{} {:.5}{}",
            "==>".black(),
            (elapsed_1 * 1000.0).to_string().black(),
            "ms".black()
        );
        println!(
            "{} Part 2 {} {}",
            "=>".black(),
            "-".black(),
            part2.bright_yellow().bold()
        );

        println!(
            "{} Example {} {}",
            "==>".black(),
            "-".black(),
            if example_part2 {
                "PASS".green().bold()
            } else {
                "FAIL".red().bold()
            }
        );

        println!(
            "{} {:.5}{}",
            "==>".black(),
            (elapsed_2 * 1000.0).to_string().black(),
            "ms".black()
        );
        println!(
            "{} Total Elapsed {} {:.5}{}",
            "=>".black(),
            "-".black(),
            (elapsed_1 * 1000.0 + elapsed_2 * 1000.0)
                .to_string()
                .yellow(),
            "ms".black()
        );
        println!(
            "{} Input {} {} bytes, {} lines",
            "=>".black(),
            "-".black(),
            input.len().to_string().yellow(),
            input_str.len().to_string().yellow()
        );
        i += 1;
    }

    util::output::divider(10);
}
