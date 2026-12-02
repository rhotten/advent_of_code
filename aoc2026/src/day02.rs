use anyhow::Result;

const WAYPOINT_ORDER: [u8;6] = [b'r', b'o', b'y', b'g', b'b', b'v'];
pub fn solve(input: &str) -> Result<usize> {
    let result = input.trim_end().as_bytes().iter().fold((0, b'r'), |acc, current_waypoint| {
        let dist = distance(acc.1, *current_waypoint);
        (acc.0 + dist, *current_waypoint)
    });
    Ok(result.0)
}

fn distance(from: u8, to: u8) -> usize {
    if from == to {
        return 6;
    }
    let from_idx = WAYPOINT_ORDER.iter().position(|waypoint| *waypoint == from).unwrap();
    let to_idx = WAYPOINT_ORDER.iter().position(|waypoint| *waypoint == to).unwrap();
    if from_idx < to_idx {
        return to_idx - from_idx;
    }
    6 + to_idx - from_idx
}