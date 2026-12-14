// Auto-generated day stub. Do not delete solve()
// Add you code to solve(), or implement other fn and call from solve().

use crate::utils;
use anyhow::Result;
use std::collections::VecDeque;

// Example template.

pub fn solve() -> Result<()> {
    // Load your input file.
    let input = utils::load_input(2026, 2)?;

    let part1 = solve_part1(&input)?;
    let part2 = solve_part2(&input)?;

    println!("Day 2 / Year 2026");
    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);

    Ok(())
}

// Rename _input variable in fn signature back to input after implementing the solution
fn solve_part1(input: &str) -> Result<impl std::fmt::Display> {
    let map = "roygbv";

    let map_queue: Vec<char> = input.trim().chars().collect();

    let mut waypoints: VecDeque<char> = map.trim().chars().collect();
    waypoints.rotate_left(1);

    let mut total_distance: usize = 0;

    for stop in map_queue {
        let distance: usize =
            if let Some(pos) = waypoints.iter().position(|&x| x == stop) {
                pos + 1
            } else {
                0
            };
        waypoints.rotate_left(distance); // +1
        total_distance += distance;
    }
    Ok(total_distance)
}

// Rename _input variable in fn signature back to input after implementing the solution
fn solve_part2(input: &str) -> Result<impl std::fmt::Display> {
    let map = "roygbv";

    let mut map_queue: Vec<char> = input.trim().chars().collect();

    let mut waypoints: VecDeque<char> = map.trim().chars().collect();
    waypoints.rotate_left(1);

    map_queue.sort_by(|a, b| {
        let val_a = waypoints.iter().position(|pos| pos == a);
        let val_b = waypoints.iter().position(|pos| pos == b);
        let resultado: i32 = match (val_a, val_b) {
            (Some(idx_a), Some(idx_b)) => {
                if idx_a < idx_b {
                    1
                } else if idx_a > idx_b {
                    -1
                } else {
                    0
                }
            }
            (Some(_), None) => -1, // 'a' vem antes de 'b'
            (None, Some(_)) => 1,  // 'b' vem antes de 'a'
            (None, None) => 0,     // empate (mantém a ordem)
        };

        resultado.cmp(&0)
    });

    let mut total_distance: usize = 0;

    for stop in map_queue {
        let distance: usize =
            if let Some(pos) = waypoints.iter().position(|&x| x == stop) {
                pos + 1
            } else {
                0
            };
        waypoints.rotate_left(distance);
        total_distance += distance;
    }
    Ok(total_distance)
}
