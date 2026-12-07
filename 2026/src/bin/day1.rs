use std::{collections::HashMap, println};

fn part1(input_lines: &Vec<String>) -> u32 {
    let mut freq_map: HashMap<i32, i32> = HashMap::new();

    input_lines
        .iter()
        .for_each(|line| {
            let id: i32 = line.parse().unwrap();
            let podium_spot = freq_map.get_mut(&id);

            // if the id is already in the podium, increment its count
            if let Some(count) = podium_spot {
                *count += 1;
            } else {
                freq_map.insert(id, 1);
            }
        });
    
    let mut entries: Vec<(i32, i32)> = freq_map.into_iter().collect();
    entries.sort_by(|a, b| b.1.cmp(&a.1));
    
    entries.iter().take(3).map(|(id, _)| *id as u32).product()
}

fn part2(input_lines: &Vec<String>) -> u32 {
    let mut freq_map: HashMap<i32, i32> = HashMap::new();

    input_lines
        .iter()
        .for_each(|line| {
            let id: i32 = line.parse().unwrap();
            let podium_spot = freq_map.get_mut(&id);

            // if the id is already in the podium, increment its count
            if let Some(count) = podium_spot {
                *count += 1;
            } else {
                freq_map.insert(id, 1);
            }
        });
    
    let mut entries: Vec<(i32, i32)> = freq_map.into_iter().collect();
    entries.sort_by(|a, b| a.1.cmp(&b.1));
    
    entries.iter().take(3).map(|(id, _)| *id as u32).product()
}

pub fn main() {
    let lines = include_bytes!("../../sample_input_data/day1.txt")
        .split(|c| c == &b'\n')
        .map(|line| String::from_utf8(line.to_vec()).unwrap())
        .collect::<Vec<String>>();

    println!("part 1: {}", part1(&lines));
    println!("part 2: {}", part2(&lines));
}
