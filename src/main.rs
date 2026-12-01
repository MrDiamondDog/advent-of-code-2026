use colored::Colorize;
use std::time::Instant;

mod days;
pub mod util;

fn print_jolly(str: &str) {
    let mut i = 0;
    for char in str.chars() {
        if i % 2 == 0 {
            print!("{}", char.to_string().bright_red().bold());
        } else {
            print!("{}", char.to_string().bright_green().bold());
        }

        i += 1;
    }
    println!();
}

fn divider(len: usize) {
    for _ in 0..len {
        print!("{}", "-".bright_red());
        print!("{}", "=".bright_green());
    }
    print!("{}", "*".bright_yellow().bold());
    for _ in 0..len {
        print!("{}", "=".bright_green());
        print!("{}", "-".bright_red());
    }
    println!();
}

fn main() {
    let days: Vec<fn() -> (String, String)> = vec![days::day1::main];

    print!("\n           ");
    print_jolly("Advent of Code 2026");

    let mut i = 0;
    for day in days {
        let start = Instant::now();

        let part1: String;
        let part2: String;
        {
            let res = day();
            part1 = res.0;
            part2 = res.1;
        }

        let end = Instant::now();
        let elapsed = end.duration_since(start);
        let elapsed_ms = elapsed.as_millis();

        divider(10);
        println!(
            "{} {}",
            "Day".bright_white(),
            (i + 1).to_string().bright_yellow()
        );
        println!(
            "{} Part 1 {} {}",
            "->".black(),
            "-".black(),
            part1.bright_yellow()
        );
        println!(
            "{} Part 2 {} {}",
            "->".black(),
            "-".black(),
            part2.bright_yellow()
        );
        println!(
            "{} Elapsed {} {:.5}{}",
            "->".black(),
            "-".black(),
            elapsed_ms.to_string().bright_yellow(),
            "ms".black()
        );
        i += 1;
    }

    divider(10);
}
