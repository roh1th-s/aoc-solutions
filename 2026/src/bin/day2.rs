use std::{collections::HashMap, println};

fn part1(input_lines: &Vec<String>) -> u32 {
    // start at red waypoint
    let program = &input_lines[0];
    let mut distance: u32 = 0;

    let waypoint_map: HashMap<char, u32> =
        HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);

    let mut curr_waypoint: char = 'r';

    program.chars().enumerate().for_each(|(_, waypoint)| {
        if waypoint == curr_waypoint {
            distance += 6;
        } else {
            let idx1 = waypoint_map[&curr_waypoint];
            let idx2 = waypoint_map[&waypoint];

            if idx2 < idx1 {
                distance += (6 - (idx1 - idx2)) as u32;
            } else {
                distance += (idx2 - idx1) as u32;
            }
        }
        curr_waypoint = waypoint;
    });

    distance
}

fn part2(input_lines: &Vec<String>) -> u32 {
    let program = &input_lines[0];

    let mut distance: u32 = 0;

    let waypoint_map: HashMap<char, u32> =
        HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);

    let mut waypoint_counts: HashMap<char, u32> =
        HashMap::from([('r', 0), ('o', 0), ('y', 0), ('g', 0), ('b', 0), ('v', 0)]);

    // count how many of each appear in the program
    program
        .chars()
        .for_each(|c| *waypoint_counts.entry(c).or_insert(0) += 1);

    let mut curr_waypoint: char = 'r';

    for (idx, ch) in "rvbgyo".char_indices() {
        let count = waypoint_counts[&ch];
        if count != 0 {
            distance += 6 * (if idx == 0 {count} else {count - 1});

            let idx1 = waypoint_map[&curr_waypoint];
            let idx2 = waypoint_map[&ch];

            if idx2 < idx1 {
                distance += (6 - (idx1 - idx2)) as u32;
            } else {
                distance += (idx2 - idx1) as u32;
            }

            curr_waypoint = ch;
        }
    }

    distance
}

pub fn main() {
    let lines = include_bytes!("../../sample_input_data/day2.txt")
        .split(|c| c == &b'\n')
        .map(|line| String::from_utf8(line.to_vec()).unwrap())
        .collect::<Vec<String>>();

    println!("part 1: {}", part1(&lines));
    println!("part 2: {}", part2(&lines));
}
