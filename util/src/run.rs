use std::fmt::Display;
use std::time::Instant;
use anyhow::Result;
use crate::io::{get_example, get_input};

pub fn run<T: Display>(solve_fn: fn(&str) -> Result<T>, day: u8, year: u16) {
    let content = get_example(day, year);
    println!("Example Solution for day {}: \n{}\n", day, format_result(solve_fn(&content)));
    let content = get_input(day, year);
    let start = Instant::now();
    let solution = solve_fn(&content);
    let time_taken = start.elapsed();
    println!(
        "Actual Solution for day {}: \n{}\nin time {:?}",
        day, format_result(solution), time_taken
    );
}

fn format_result<T: Display>(result: Result<T>) -> String {
    match result {
        Ok(value) => value.to_string(),
        Err(err) => format!("Error: {err:?}"),
    }
}
