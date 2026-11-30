use std::fs;

fn read_file (file_name : &str) -> String {
    let contents = fs::read_to_string(file_name)
    .expect("Something went wrong reading the file");

    contents
}

fn main() {

    println!("Hello, world!");
}

//let file_contents = read_file("files/test.txt");
//
//let contents_str: Vec<&str> = file_contents
//.lines().collect();
//
//let contents_int: Vec<u64> = file_contents
//.lines()
//.map(|line| line.trim().parse().unwrap())
//.collect();
