use std::fs;
use std::collections::HashMap;

fn main() {
    println!("Day 2!");
    let program = fs::read_to_string("data/day_2.txt").expect("Should have been able to read the file");

    // Create hashmap for waypoints
    let waypoints = HashMap::from([
        ('r', 0),
        ('o', 1),
        ('y', 2),
        ('g', 3),
        ('b', 4),
        ('v', 5)
    ]);

    let instructions = program.chars();
    let mut current_char: char = 'r';    // starts at r

    let mut distance = 0;

    // Loop through each character
    for c in instructions {
        // Get difference between c and current char
        if waypoints.contains_key(&c) && waypoints.contains_key(&current_char) {
            let mut diff: i32 = waypoints[&c] - waypoints[&current_char];
            // If diff is less than 1, then we will add the length of waypoints to it
            if diff < 1 {
                diff += waypoints.len() as i32;
            }
            distance += diff;
        }
        // update the current char
        current_char = c;
    }
    println!("{distance}");
}