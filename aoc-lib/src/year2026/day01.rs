// Auto-generated day stub. Do not delete solve()
// Add you code to solve(), or implement other fn and call from solve().

use std::cmp::Reverse;

use crate::utils;
use anyhow::Result;
// Example template.

pub fn solve() -> Result<()> {
    // Load your input file.
    let input = utils::load_input(2026, 1)?;

    let part1 = solve_part1(&input)?;
    let part2 = solve_part2(&input)?;

    println!("Day 1 / Year 2026");
    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);

    Ok(())
}

// Rename _input variable in fn signature back to input after implementing the solution
fn solve_part1(input: &str) -> Result<impl std::fmt::Display> {
    let id_list: Vec<i32> = input
        .trim()
        .split("\n")
        .map(|s| s.trim().parse::<i32>().unwrap_or_default())
        .collect();

    let mut results: Vec<(i32, u16)> = Vec::new();

    for id in &id_list {
        if results.iter().any(|(cmp_id, _)| cmp_id == id) {
            continue;
        }

        let mut count: u16 = 0;

        for aux_id in &id_list {
            if id == aux_id {
                count += 1;
            }
        }
        results.push((*id, count));
    }
    results.sort_by_key(|entry| Reverse(entry.1));

    let mut product: i32 = 1;

    for i in 0..3 {
        product *= results[i].0;
    }

    Ok(product)
}

// Rename _input variable in fn signature back to input after implementing the solution
fn solve_part2(input: &str) -> Result<impl std::fmt::Display> {
    let id_list: Vec<i32> = input
        .trim()
        .split("\n")
        .map(|s| s.trim().parse::<i32>().unwrap_or_default())
        .collect();

    let mut results: Vec<(i32, u16)> = Vec::new();

    for id in &id_list {
        if results.iter().any(|(cmp_id, _)| cmp_id == id) {
            continue;
        }

        let mut count: u16 = 0;

        for aux_id in &id_list {
            if id == aux_id {
                count += 1;
            }
        }
        results.push((*id, count));
    }
    results.sort_by_key(|entry| entry.1);

    let mut product: i32 = 1;

    for i in 0..3 {
        product *= results[i].0;
    }

    Ok(product)
}
