use std::collections::HashMap;

fn init_hashmap() -> HashMap<char, u64> {
    let mut result: HashMap<char, u64> = HashMap::new();

    result.insert('r', 0);
    result.insert('o', 1);
    result.insert('y', 2);
    result.insert('g', 3);
    result.insert('b', 4);
    result.insert('v', 5);

    result
}

fn part_1 (file_contents: String, rel_positions: HashMap<char, u64>) -> u64 {
    let mut current_pos : u64 = 0;
    let mut current_char = 'r';

    for letter in file_contents.chars() {
        let &new_pos = rel_positions.get(&letter).unwrap();
        let &old_pos = rel_positions.get(&current_char).unwrap();

        let dist : u64;

        if old_pos < new_pos {
            dist = new_pos - old_pos;
        } else {
            dist = 6 - old_pos + new_pos;
        }
        current_pos += dist;
        current_char = letter;
    }

    current_pos
}

fn part_2 (file_contents: String, rel_positions: HashMap<char, u64>) -> u64 {
    let mut num_colours:[u64; 6] = [0; 6];

    for letter in file_contents.chars() {
        let &pos = rel_positions.get(&letter).unwrap();

        num_colours[pos as usize] += 1
    }

    let mut movement:u64 = 0;
    let mut prev_pos:u64 = 0;

    for i in (0..6).rev() {
        let current: u64;

        if i+1 == 6 {
            current = 0;
            movement += 6 * num_colours[current as usize];
        } else {
            current = i + 1;
            if num_colours[current as usize] != 0 {
                let change: u64;

                change = match prev_pos {
                    0 => current,
                    _ => 6 - prev_pos + current
                };

                movement += (change)
                    + 6 * (num_colours[current as usize] - 1);

                prev_pos = current;
            }
        }
    }
    movement
}

pub fn solution(file_contents: String) -> (u64, u64) {
    let rel_positions = init_hashmap();
    let pos_1 = part_1(file_contents.clone(), rel_positions.clone());

    let pos_2 = part_2(file_contents.clone(), rel_positions.clone());

    (pos_1, pos_2)
}