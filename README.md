# Advent of Code 2026

This is my set of solutions to the advent of code I have chosen to use this as an opportunity to learn rust.

## Rules

I have chosen to simply have 1 rule, no code may be written by AI, that means that no AI will ever see or have access to my code. I will try my best to complete this challenge without ever consulting an LLM however it may be used to supplement documentation.

Any use of AI to supplement documentation will be noted in this README.

I am not including the local completion model bundled with RustRover, without which I do not believe I would be able to complete this challenge in any reasonable timeframe.

I will document my chosen solution in the README as I complete this journey.

## Code

I have chosen to read the files from the `main.rs` since this is the same function each time, however formatting the file will be done from within each day file.

### Day 1

I formatted the data into a `Vec<u64>`. Once I had this I looped through the entire array of ID values and added each new one to a hashmap of the id number and the number of times it appeared. Once I had this hashmap I looped through the hashmap and checked the number of appearances against a list of the top/bottom 3 IDs. I then added and shifted the checked ID, once the entire hashmap was iterated I returned the product of the ID values.

This solution is $O(n\times m)$ time complexity, where $n$ is the number of IDs and $m$ is the number of unique IDs.
