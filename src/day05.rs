fn format_data(raw_data: String) -> Vec<Vec<char>> {
    raw_data.
        split(" ")
        .map(|s| s.trim_matches('[').trim_matches(']').to_owned().chars().collect())
        .collect()
}

fn append_digit(command: &Vec<char>, value: i32) -> i32 {
    if value != 0 {
        let mut string_val = value.to_string().to_owned();
        string_val.push(command[0]);
        string_val.parse::<i32>().unwrap()
    } else {
        command[0].to_digit(10).unwrap() as i32
    }
}

fn multiply(command: &Vec<char>, value: i32) -> i32 {
    value * command[1].to_digit(10).unwrap() as i32
}

fn divide(command: &Vec<char>, value: i32) -> i32 {
    value / command[1].to_digit(10).unwrap() as i32
}

fn change_digit(command: &Vec<char>, value: i32) -> i32 {
    let mut string_val = value.to_string();
    string_val = string_val.replace(command[0], command[3].to_string().as_str());
    string_val.parse::<i32>().unwrap()
}

fn oct_rep(value: i32) -> i32 {
    let oct: String = format!("{value:o}");
    oct.parse::<i32>().unwrap()
}

fn rem_last_value(value: i32) -> i32 {
    let mut string_value: String = value.to_string();
    let length = string_value.len();
    if length <= 1 {
        0
    } else {
        string_value.remove(length - 1);
        string_value.parse::<i32>().unwrap()
    }
}

fn perform_command(command: &Vec<char>, value: i32) -> i32 {
    match command[0] {
        '*' => multiply(&command, value),
        '/' => divide(&command, value),
        'o' => oct_rep(value),
        'b' => rem_last_value(value),
        _ => match command.len() {
            1 => append_digit(&command, value),
            _ => change_digit(&command, value),
        }
    }
}

fn part_1(formatted_data: Vec<Vec<char>>) -> i32 {
    let mut unique_vals: Vec<i32> = Vec::new();

    for i in formatted_data.clone() {
        for j in formatted_data.clone() {
            for k in formatted_data.clone() {
                let mut value = 0;
                value = perform_command(&i, value);
                value = perform_command(&j, value);
                value = perform_command(&k, value);

                if !unique_vals.contains(&value) {
                    unique_vals.push(value);
                }
            }
        }
    }

    let mut sum = 0;
    for i in unique_vals {
        sum += i;
    }

    sum
}

fn part_2(formatted_data: Vec<Vec<char>>) -> i32 {
    let mut visited: Vec<i32> = Vec::new();
    let mut to_check: Vec<i32> = Vec::new();
    visited.push(0);
    to_check.push(0);

    while to_check.len() > 0 {
        let val = to_check.pop().unwrap();
        for i in formatted_data.clone() {
            let new_val = perform_command(&i, val);
            if (new_val > 9999) | (visited.contains(&new_val)) {
                continue
            }
            visited.push(new_val);
            to_check.push(new_val);
        }
    }
    let mut sum = 0;
    for i in visited {
        sum += i;
    }
    sum
}

pub fn solution(file_contents: String) -> (i32, i32) {
    let formatted_data = format_data(file_contents);
    
    let part_1 = part_1(formatted_data.clone());
    let part_2 = part_2(formatted_data);

    (part_1, part_2)
}