use colored::Colorize;

pub fn divider(len: usize) {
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

pub fn print_jolly(str: &str) {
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
