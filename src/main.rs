use colored::Colorize;
use std::{fs, time::Instant};

use crate::util::input::{read_input, split_by};

mod days;
pub mod util;

fn main() {
    let days: Vec<fn() -> (fn() -> String, fn() -> String)> = vec![days::day1::main];

    print!("\n           ");
    util::output::print_jolly("Advent of Code 2026");

    let mut i = 0;
    for day in days {
        let input = fs::read(format!("./days/{}.txt", i + 1))
            .expect(&format!("Input file for day {} does not exist!", i + 1));
        let input_str = split_by("\n", read_input(i + 1));

        let start_1 = Instant::now();
        let part1 = (day().0)();
        let end_1 = Instant::now();

        let start_2 = Instant::now();
        let part2 = (day().1)();
        let end_2 = Instant::now();

        let elapsed_1 = end_1.duration_since(start_1).as_secs_f64();
        let elapsed_2 = end_2.duration_since(start_2).as_secs_f64();

        util::output::divider(10);
        println!(
            "{} {}",
            "Day".bold(),
            (i + 1).to_string().bright_yellow().bold()
        );
        println!(
            "{} Part 1 {} {}",
            "=>".black(),
            "-".black(),
            part1.bright_yellow().bold()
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
