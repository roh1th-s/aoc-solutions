use std::{collections::HashMap, println};

fn part1(input_lines: &Vec<String>) -> u32 {
    let mut total_instr: u32 = 0;

    input_lines.iter().for_each(|barcode| {
        let len = barcode.len();

        if len == 0 {
            return;
        }

        let chars_vec: Vec<char> = barcode.chars().collect();

        // loop 0 to second last index
        for i in 0..(len - 1) {
            let mut substr: Vec<char> = barcode[0..=i].chars().collect();

            // check if this substr can be used to construct rest of barcode
            let mut curr_substr_idx = 0;
            let mut valid = true;
            for j in (i + 1)..len {
                let mut curr_susbtr_char = substr[curr_substr_idx];

                if curr_susbtr_char == '?' {
                    // from now, we have to use the current char in the barcode to replace the '?' in
                    // the substr, if curr. char is ?, then this has no effect
                    curr_susbtr_char = chars_vec[j];
                    substr[curr_substr_idx] = curr_susbtr_char;
                }

                curr_substr_idx = (curr_substr_idx + 1) % substr.len();

                if (chars_vec[j] == curr_susbtr_char) || (chars_vec[j] == '?') {
                    continue;
                } else {
                    valid = false;
                    break;
                }
            }

            if valid {
                //println!("{}  =  {}", barcode, substr.iter().collect::<String>());
                total_instr += substr.len() as u32;
                return;
            }
        }

        // if we reach here, then we cant use a substring to print barcode
        // we need to use the entire barcode
        total_instr += len as u32;
    });

    total_instr
}

fn part2(input_lines: &Vec<String>) -> u32 {
    let giant_barcode = input_lines.join("");

    part1(&vec![giant_barcode])
}

pub fn main() {
    let lines = include_bytes!("../../sample_input_data/day4.txt")
        .split(|c| c == &b'\n')
        .map(|line| String::from_utf8(line.to_vec()).unwrap())
        .collect::<Vec<String>>();

    println!("part 1: {}", part1(&lines));
    println!("part 2: {}", part2(&lines));
}
