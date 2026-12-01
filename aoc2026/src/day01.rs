use std::collections::HashMap;
use std::fmt::Display;
use anyhow::Result;

pub fn solve(input: &str) -> Result<impl Display + use<>> {
    let map = input
        .lines()
        .map(|id| id.parse::<u32>().unwrap())
        .fold(HashMap::<u32, u32>::new(), |mut acc, id| {
            acc.entry(id).and_modify(|value| *value += 1).or_insert(1);
            acc
        });

    let mut sorted = map.iter().collect::<Vec<_>>();
    sorted.sort_unstable_by(|(_, count_a), (_, count_b)| count_a.cmp(count_b));
    let result = sorted[0].0 * sorted[1].0 * sorted[2].0;
    Ok(result)
}
