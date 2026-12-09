use std::{collections::HashMap, println};

fn part1(input_lines: &Vec<String>) -> u32 {
    let grid: Vec<Vec<bool>> = input_lines
        .iter()
        .map(|line| line.chars().map(|c| c == '#').collect::<Vec<bool>>())
        .collect();

    let mut n_squares: u32 = 0;

    for y in 0..grid.len() - 1 {
        for x in 0..grid[y].len() - 1{
            if grid[y][x] {
                let max_square_size = (grid.len() - x).min(grid.len() - y);
                // check all squares
                for n in 2..=max_square_size {
                    // check for four corners
                    if grid[y][x + n - 1] && grid[y + n - 1][x] && grid[y + n - 1][x + n - 1] {
                        n_squares += 1;
                    }
                }
            } 
        }
    }
    
    n_squares
}

fn part2(input_lines: &Vec<String>) -> u32 {
    0
}

pub fn main() {
    let lines = include_bytes!("../../sample_input_data/day3.txt")
        .split(|c| c == &b'\n')
        .map(|line| String::from_utf8(line.to_vec()).unwrap())
        .collect::<Vec<String>>();

    println!("part 1: {}", part1(&lines));
    println!("part 2: {}", part2(&lines));
}
