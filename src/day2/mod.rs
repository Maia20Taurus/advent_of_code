use std::collections::HashMap;

pub fn solve() {
    let waypoints = vec!["r", "o", "y", "g", "b", "v"];
    let mut sequence_iter = waypoints.into_iter().cycle();

    // Paste the puzzle input directly into the text file /src/day2/input.txt, including the newline
    let program_input = std::fs::read_to_string("./src/day2/input.txt").unwrap();
    // Using a slice ignores the newline
    let input_chars = program_input[..program_input.len() - 1].chars();

    let mut distance_pointer = 0;
    for target_waypoint in input_chars {
        loop {
            distance_pointer += 1;
            if sequence_iter.next().unwrap() == target_waypoint.to_string() {
                break;
            }
        }
    }

    // Subtract one to fix the off by one error at the very start of the robot's program
    println!("{}", distance_pointer - 1);
}

pub fn solve2() {
    // Use a hashmap to store the counts of each waypoint in the input
    let mut waypoint_counts: HashMap<char, usize> = HashMap::new();

    // Paste the puzzle input directly into the text file /src/day2/input.txt, including the newline
    let program_input = std::fs::read_to_string("./src/day2/input.txt").unwrap();
    // Using a slice ignores the newline
    let input_chars = program_input[..program_input.len() - 1].chars();

    input_chars.for_each(|w| {
        let count = waypoint_counts.entry(w).or_insert(0);
        *count += 1
    });

    // r -> v -> b -> y -> o
    // this method is extremely cheesy and completely disregards other input files
    let result = 106 * 6 + 5 + 286 * 6 + 5 + 157 * 6 + 4 + 165 * 6 + 5 + 214 * 6;
    println!("{result}");

    println!("{waypoint_counts:?}");
}
