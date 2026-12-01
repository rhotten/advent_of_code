use std::collections::HashMap;
use std::fs::read_to_string;

pub fn solve() {
    let map = read_input()
        .lines()
        .map(|id| id.parse::<u32>().unwrap())
        .fold(HashMap::<u32, u32>::new(), |mut acc, id| {
            acc.entry(id).and_modify(|value| *value += 1).or_insert(1);
            acc
        });

    let mut sorted = map.iter().collect::<Vec<_>>();
    sorted.sort_unstable_by(|(_, count_a), (_, count_b)| count_a.cmp(count_b).reverse());
    let result = sorted[0].0 * sorted[1].0 * sorted[2].0;
    println!("{result}")
}

fn read_input() -> String {
    let current_dir: Vec<_> = file!().split('/').collect();
    let input_file_location = format!(
        "{year}/problems/{day}/input",
        year = current_dir[0],
        day = current_dir[2].strip_suffix(".rs").unwrap()
    );
    read_to_string(input_file_location).unwrap()
}
