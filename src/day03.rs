fn bool_map(input: String) -> Vec<Vec<bool>> {
    input
        .trim()
        .lines().map(|l| l.chars()
        .map(|c| c == '#')
        .collect())
        .collect()
}

fn check_flat_square(input: &Vec<Vec<bool>>, pos_1: usize, pos_2: usize, row: usize) -> bool {
    let diff = pos_2 - pos_1;
    if diff+row < input.len() {
        input[row + diff][pos_1] && input[row + diff][pos_2]
    } else { false }
}

fn check_square(
    input: &Vec<Vec<bool>>,
    y_pos_1: usize,
    x_pos_1: usize,
    y_pos_2: usize,
    x_pos_2: usize) -> bool {
    let y_diff = y_pos_2 - y_pos_1;
    let x_diff = x_pos_2 - x_pos_1;

    if ((x_pos_1 as i64) - (y_diff as i64) >= 0) && (y_pos_2 + x_diff < input.len()) {
        input[y_pos_1 + x_diff][x_pos_1 - y_diff] && input[y_pos_2 + x_diff][x_pos_2 - y_diff]
    } else { false }
}

fn part_1(places: &Vec<Vec<bool>>, width:usize, height:usize) -> u64 {
    let mut tot: u64 = 0;

    for i in 0..height-1 {
        for j in 0..width-1 {
            if places[i][j] {
                for k in j+1..width {
                    if places[i][k] {
                        if check_flat_square(&places, j, k, i) {
                            tot += 1
                        }
                    }
                }
            }
        }
    }
    tot
}

fn part_2(places: &Vec<Vec<bool>>, width:usize, height:usize) -> u64 {
    let mut tot: u64 = 0;
    for y_top in 0..height-1 {
        for x_top in 0..width-1 {
            if places[y_top][x_top] {
                for y  in y_top..height {
                    for x  in x_top+1..width {
                        if places[y][x] {
                            let square = check_square(&places, y_top, x_top, y, x);

                            if square {
                                tot += 1
                            }
                        }
                    }
                }
            }
        }
    }
    tot
}

pub fn solution (input: String) -> (u64, u64) {
    let places = bool_map(input);

    let width = places[0].len();
    let height = places.len();

    let part_1 = part_1(&places, width, height);
    let part_2 = part_2(&places, width, height);

    (part_1, part_2)
}