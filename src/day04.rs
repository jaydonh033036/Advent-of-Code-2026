fn format_data_1(input: &String) -> Vec<Vec<char>> {
    input.lines().map(|l| l.trim_matches('?').chars().collect()).collect()
}

fn format_data_2(input: &String) -> Vec<char> {
    let iterator:Vec<String> = input.lines().map(|s| s.to_string()).collect();

    let mut ret_string: String = ' '.to_string().to_owned();
    for i in iterator {
        let string_i = i.to_owned();
        ret_string.push_str(&i)
    };
    ret_string.trim().to_string().chars().collect()
}

fn fin_min (row:&Vec<char>) -> u32 {

    let mut min: usize = 0;
    let mut found = false;

    while !found {
        min += 1;
        found = true;

        let mut slots: Vec<char> = vec!['?'; min];

        for (i, &val) in row.iter().enumerate() {
            if val == '?' {
                continue;
            }
            if slots[i % min] == '?' {
                slots[i % min] = val;
            } else if slots[i % min] != val {
                found = false;
                break;
            }
        }

    }
    min as u32
}

fn part_1(formatted: &Vec<Vec<char>>) -> u32 {
    let mut tot: u32 = 0;
    let mut min: u32;
    for row in formatted {
        let mut j:usize = 1;
        let mut found = false;
        while j < row.len() {
            found = true;
            if row[j] != '?' {
                break
            }
            j += 1;
            found = false
        }
        if !found {
            min = 1;
        } else {
            min = fin_min(&row);
        }
        tot = tot + min;
    }
    tot
}

pub fn solution(file_contents: String) -> (u32, u32) {
    let formatted_1 = format_data_1(&file_contents);
    let formatted_2 = format_data_2(&file_contents);

    let part_1 = part_1(&formatted_1);
    let part_2 = fin_min(&formatted_2);

    (part_1, part_2)
}