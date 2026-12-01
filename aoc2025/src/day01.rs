use std::fmt::Display;
use anyhow::Result;

const START: i64 = 50;

pub fn solve(input: &str) -> Result<impl Display + use<>> {
    let operations = input
        .lines()
        .map(|line| {
            let first_char = line.as_bytes()[0];
            let number_string: String = line.chars().skip(1).collect();
            match first_char {
                b'L' => number_string.parse::<i64>().unwrap().checked_neg().unwrap(),
                b'R' => number_string.parse::<i64>().unwrap(),
                _ => panic!("first char in input line is not L or R"),
            }
        });
    let mut current_position = START;
    let mut zeros = 0;
    for mut op in operations {
        let at_zero = current_position == 0;
        let total_rounds = op.abs() / 100;
        zeros += total_rounds;
        op %= 100;
        current_position += op;
        if !at_zero && op != 0 && (current_position <= 0 || current_position >= 100) {
            zeros += 1
        }
        current_position += 100;
        current_position %= 100;
    }

    Ok(zeros)
}
