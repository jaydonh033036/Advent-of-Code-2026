use std::fs;

fn read_file (file_name : &str) -> String {
    let contents = fs::read_to_string(file_name)
    .expect("Something went wrong reading the file");

    contents
}

fn main() {
    let file_contents = read_file("files/test.txt");

    println!("{}", file_contents);
}
