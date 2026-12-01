use std::fs;

pub fn read_input(day: usize) -> String {
    fs::read_to_string(format!("./days/{}.txt", day))
        .unwrap()
        .trim()
        .to_string()
}

pub fn split_by(delimeter: &str, str: String) -> Vec<String> {
    str.split(delimeter).map(|s| s.to_string()).collect()
}

pub fn parse_int_vec(vec: Vec<String>) -> Vec<i32> {
    vec.iter().map(|s| s.parse::<i32>().unwrap()).collect()
}
