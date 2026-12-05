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

This solution is $O(n + m)$ time complexity, where $n$ is the number of IDs and $m$ is the number of unique IDs.

### Day 2

I left the puzzle input as a single string and looped through the characters. Today I chose again to use a hashmap to assign each character a relative position from 0 to 5. For the first part I just had to figure out the distance between a current position and the position before it and add that to a running total of the distance moved. This had 2 possibilities, either the current position had a greater index and I could use $d=f-i$, where $d$ is the distance moved, $f$ is the end position and $i$ is the start position. Or if $i>f$ we use $d=6-i+f$.

The second part I decided to use a fixed list where the indexes were the relative positions and the value is the number of times they appear. I looped through the string to create this list and once I had it I looped through backwards: $0,5,4,3,2,1$. at each index I checked if there were any values, if there were I would add the distance traveled to get from the previous and then $6\times$ the amount of that value. If the distance was updated then the previous position was also updated.

Part 1 has an $O(n)$ time complexity and part 2 has $O(n+6)\approx O(n)$ the same as yesterday, but with a fixed $m$ this time.

### Day 3

Formatting today's puzzle input proved harder than expected, I chose to map each map point to a boolean value, true for tree and false for ground.

My solution to part 1 looped through the entire grid and if a value was a tree it would then check the rest of the row to see if that was also a tree. If it is then it checks the positions at what would be the other 2 corners to see if they are also trees. This solution runs in $O(n^3)$ time, where $n$ is the side length.

For part 2 I used a similar method but this time I had to check the entire rest of the grid, increasing it to $O(n^4)$. I am not very happy with this time complexity, but I cannot think of how to reduce it.

### Day 4

Today I formatted the input in two different ways for the different parts, for part 1 I used a 'Vec<Vec<char>>', for part 2 I simply used a `Vec<char>` with all the rows joined. I trimmed all the leading and trailing ?s to make it easier, since this loses no generality.

Today proved to be difficult conceptually, once I figured out the solution it became clear how to implement it. I started by considering a set of length 1 and then comparing this to each of the values in the rest of the barcode, if there were any mismatches I would move on. For a string of length 2, the first place would be the first value at the start of the barcode and the second would be a wildcard, as I compared I filled in any wildcards in the testing pattern. This meant that I could find the solution in $O(n)$ time, where $n$ is the number of rows, and we consider the length of each barcode to be negligible.

For part 2 luckily the logic carries over so this solution worked in $O(n^2)$ time, where $n$ is the total number of characters.

### Day 5

I formatted today's input as a `Vec<Vec<char>>`, where each row in the vector is a command, having it split like this made it easier to understand the commands.

For part 1 I simply looped through all the possible combinations and put each unique one into a vector that is then looped and summed over, this is $O(N^3)$, where $N$ is the number of commands.

Part 2 was more complicated, the way I chose to solve it was to keep two vectors, the visited positions and the to do position, The visited positions was an array of positions I knew were accessible. The to do array was the positions I had reached but had not branched from. They each start with 0 and for each popped value from the to do I checked each value it could go to, to see if it had been visited before or exceeded the digit limit. If it did neither then it was added to the visited and the to do list. This solution has a worst case of $O(V^2 N)$, where $V$ is the total possible digits that the screen can display. This is because we check at most all of the values and require $V$ computations to lookup if the value is used or not.

This solution is the slowest I have made so far and could do with some optimizations, like a boolean map.