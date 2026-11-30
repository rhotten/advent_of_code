use std::fs::read_to_string;

const START: i64 = 50;

pub fn solve() {
    let current_dir: Vec<_> = file!().split('/').collect();
    let input_file_location = format!(
        "{year}/problems/{day}/input",
        year = current_dir[0],
        day = current_dir[2].strip_suffix(".rs").unwrap()
    );
    let read = read_to_string(input_file_location)
        .unwrap();
    let operations = read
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
    let mut acc = START;
    let mut zeros = 0u32;
    for op in operations {
        acc += op;
        acc %= 100;
        acc += 100;
        acc %= 100;
        if acc == 0 {
            zeros += 1
        }
    }

    println!("{zeros}");
}
