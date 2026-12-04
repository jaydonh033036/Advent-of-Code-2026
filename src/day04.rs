fn format_data(input: String) -> Vec<Vec<char>> {
    input.lines().map(|l| l.trim_matches('?').chars().collect()).collect()
}

fn fin_min (row:&Vec<char>, j:usize) {
    println!("{:?}, {}", row, j);
}

pub fn solution(file_contents: String) {
    let formatted = format_data(file_contents);

    let mut min:u32;
    for (i, row) in formatted.iter().enumerate() {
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
            min = 1
        } else {
            fin_min(row, j);
        }
    }
}