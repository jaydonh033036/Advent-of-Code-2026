mod day04;

use std::fs;

fn read_file (file_name : &str) -> String {
    let contents = fs::read_to_string(file_name)
    .expect("Something went wrong reading the file");

    contents
}

fn main() {
    println!("Day 4:");
    let file_contents = read_file("files/day04.txt");
    let (part_1, part_2) = day04::solution(file_contents);
    println!("Part 1: {}", part_1);
    println!("Part 2: {}\n", part_2);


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
