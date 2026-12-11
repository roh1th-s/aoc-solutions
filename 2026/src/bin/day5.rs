use std::collections::HashSet;

enum ButtonType {
    Append { value: u32 },
    Multiply { value: u32 },
    Divide { value: u32 },
    Replace { orig: u32, new: u32 },
    Octal,
    Backspace,
}

impl std::fmt::Debug for ButtonType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ButtonType::Append { value } => write!(f, "[{}]", value),
            ButtonType::Multiply { value } => write!(f, "[*{}]", value),
            ButtonType::Divide { value } => write!(f, "[/{}]", value),
            ButtonType::Replace { orig, new } => write!(f, "[{}->{}]", orig, new),
            ButtonType::Octal => write!(f, "[oct]"),
            ButtonType::Backspace => write!(f, "[bksp]"),
        }
    }
}

fn apply_button_press(val: u32, btn_type: &ButtonType) -> u32 {
    let new_val = match btn_type {
        ButtonType::Append { value } => (val.to_string() + &value.to_string())
            .parse::<u32>()
            .unwrap(),
        ButtonType::Multiply { value } => val * value,
        ButtonType::Divide { value } => val / value,
        ButtonType::Replace { orig, new } => val
            .to_string()
            .replace(&orig.to_string(), &new.to_string())
            .parse::<u32>()
            .unwrap(),
        ButtonType::Octal => {
            let octal_str = format!("{:o}", val);
            octal_str.parse::<u32>().unwrap()
        }
        ButtonType::Backspace => val / 10,
    };

    // microwave can only display 4 digits
    if new_val > 9999 {
        val
    } else {
        new_val
    }
}

fn recursively_apply_buttons(
    buttons: &Vec<ButtonType>,
    depth: i32,
    init_val: u32,
    sum: &mut u32,
    seen_results: &mut HashSet<u32>,
) {
    if depth == 0 {
        return;
    }

    for btn in buttons {
        if init_val == 0
            && !matches!(btn, ButtonType::Append { .. })
            && !matches!(btn, ButtonType::Replace { orig: 0, new: _ })
        {
            // skip non-append / replace buttons if init val is 0
            continue;
        }
        let new_val = apply_button_press(init_val, btn);

        if new_val == init_val {
            // skip if the button press does not change the value
            continue;
        }
        if !seen_results.contains(&new_val) {
            seen_results.insert(new_val);
            *sum += new_val;
        } else {
            // skip if we have already seen this result
            continue;
        }
        recursively_apply_buttons(
            buttons,
            if depth == -1 { depth } else { depth - 1 },
            new_val,
            sum,
            seen_results,
        );
    }
}

fn part1(buttons: &Vec<ButtonType>) -> u32 {
    let mut final_sum: u32 = 0;
    let mut seen_results: HashSet<u32> = HashSet::new();

    recursively_apply_buttons(&buttons, 3, 0, &mut final_sum, &mut seen_results);

    final_sum
}

fn part2(buttons: &Vec<ButtonType>) -> u32 {
    let mut final_sum: u32 = 0;
    let mut seen_results: HashSet<u32> = HashSet::new();

    // depth -1 means infinite recursion until you run out of possibilities
    recursively_apply_buttons(&buttons, -1, 0, &mut final_sum, &mut seen_results);

    final_sum
}

pub fn main() {
    let lines = include_bytes!("../../sample_input_data/day5.txt")
        .split(|c| c == &b'\n')
        .map(|line| String::from_utf8(line.to_vec()).unwrap())
        .collect::<Vec<String>>();

    let buttons: Vec<ButtonType> = lines[0]
        .split(" ")
        .map(|s| {
            let btn_content = s.trim().replace("[", "").replace("]", "");
            match btn_content {
                _ if btn_content.contains("bksp") => ButtonType::Backspace,
                _ if btn_content.contains("oct") => ButtonType::Octal,
                _ if btn_content.contains("->") => {
                    let nums: Vec<u32> = btn_content
                        .split("->")
                        .map(|s| s.parse::<u32>().unwrap())
                        .collect();

                    ButtonType::Replace {
                        orig: nums[0],
                        new: nums[1],
                    }
                }
                _ if btn_content.contains("/") => ButtonType::Divide {
                    value: btn_content[1..].parse::<u32>().unwrap(),
                },
                _ if btn_content.contains("*") => ButtonType::Multiply {
                    value: btn_content[1..].parse::<u32>().unwrap(),
                },
                _ => ButtonType::Append {
                    value: btn_content.parse::<u32>().unwrap(),
                },
            }
        })
        .collect();

    println!("part 1: {}", part1(&buttons));
    println!("part 2: {}", part2(&buttons));
}
