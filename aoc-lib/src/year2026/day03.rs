// Auto-generated day stub. Do not delete solve()
// Add you code to solve(), or implement other fn and call from solve().

use std::collections::VecDeque;

use crate::utils;
use anyhow::Result;

// Example template.

pub fn solve() -> Result<()> {
    // Load your input file.
    let input = utils::load_input(2026, 3)?;

    let part1 = solve_part1(&input)?;
    let part2 = solve_part2(&input)?;

    println!("Day 3 / Year 2026");
    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);

    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Tree {
    x: usize,
    y: usize,
}

fn count_straight_squares(
    mut trees_map: VecDeque<VecDeque<Tree>>,
    square_count: &mut i32,
) {
    while let Some(mut top_row) = trees_map.pop_front() {
        while let Some(top_left) = top_row.pop_front() {
            for top_right in &top_row {
                let side_length = top_right.x - top_left.x;
                let rows_below_offset = side_length - 1;

                let Some(bottom_row) = trees_map.get(rows_below_offset) else {
                    continue;
                };

                if bottom_row.iter().any(|tree| tree.x == top_left.x)
                    && bottom_row.iter().any(|tree| tree.x == top_right.x)
                {
                    *square_count += 1;
                }
            }
        }
    }
}

fn count_diagonal_squares(
    mut trees_map: VecDeque<VecDeque<Tree>>,
    square_count: &mut i32,
) {
    while let Some(mut top_row) = trees_map.pop_front() {
        while let Some(top_left) = top_row.pop_front() {
            for top_right in &top_row {
                let side_length = top_right.x - top_left.x;
                let rows_below_offset = side_length - 1;

                let Some(bottom_row) = trees_map.get(rows_below_offset) else {
                    continue;
                };
            }
        }
    }
}

fn generate_trees_map(input: &str) -> VecDeque<VecDeque<Tree>> {
    let mut trees_map: VecDeque<VecDeque<Tree>> = VecDeque::new();
    for (y, row) in input.trim().lines().enumerate() {
        let mut row_trees: VecDeque<Tree> = VecDeque::new();
        for (x, cell) in row.chars().enumerate() {
            if cell == '#' {
                row_trees.push_back(Tree { x, y });
            }
        }
        trees_map.push_back(row_trees);
    }
    trees_map
}

// Rename _input variable in fn signature back to input after implementing the solution
fn solve_part1(input: &str) -> Result<impl std::fmt::Display> {
    let trees_map: VecDeque<VecDeque<Tree>> = generate_trees_map(input);
    let mut square_count = 0;
    count_straight_squares(trees_map, &mut square_count);
    Ok(square_count)
}

// Rename _input variable in fn signature back to input after implementing the solution
fn solve_part2(input: &str) -> Result<impl std::fmt::Display> {
    let trees_map: VecDeque<VecDeque<Tree>> = generate_trees_map(input);
    let mut square_count = 0;
    count_straight_squares(trees_map.clone(), &mut square_count);
    count_diagnoal_squares(trees_map, &mut square_count);
    Ok(square_count)
}
