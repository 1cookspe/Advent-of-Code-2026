use std::fs;
use std::collections::HashMap;
// use std::hash::Hash;

fn part_1(program: &String, waypoints: &HashMap<char, i32>) {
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

fn part_2(program: &String, waypoints: &HashMap<char, i32>) {
    let mut instructions: Vec<char> = program.chars().collect();
    let mut current_char: char = 'r';    // starts at r

    let letter_arr = ['r', 'o', 'y', 'g', 'b', 'v'];

    let mut total_dist: i32 = 0;

    let num_waypoints = waypoints.len();

    // Loop until we have used all letters
    while instructions.len() > 0 {
        // Ideally, we want to choose a letter that is the same as the current character for maximum distance
        let mut optimal_char: char = current_char;
        // Find the index to remove
        let mut index_to_remove: i32 = -1;
        // Check if the optimal letter is available
        while index_to_remove == -1 {
            // Check if this char is available
            let index = instructions.iter().position(|&x| x == optimal_char);
            if let Some(i) = index {
                // println!("Found! Removing {i}");
                // Found!
                index_to_remove = i as i32;
                // Get current distance
                let mut diff: i32 = waypoints[&optimal_char] - waypoints[&current_char];
                // If diff is less than 1, then we will add the length of waypoints to it
                if diff < 1 {
                    diff += waypoints.len() as i32;
                }
                total_dist += diff;
                // Update current char
                current_char = optimal_char;
            }
            // Get the next most optimal letter
            let next_optimal_index = (&waypoints[&optimal_char] - 1).rem_euclid(num_waypoints as i32) as i32;
            // println!("next_optimal_index = {next_optimal_index}");
            optimal_char = letter_arr[next_optimal_index as usize];
        }
        // Optimal char has been found; remove it from instructions
        instructions.swap_remove(index_to_remove as usize);
        let num_instructions = instructions.len();
        println!("n i = {num_instructions}");
    }

    println!("{total_dist}");
}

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

    part_1(&program, &waypoints);
    part_2(&program, &waypoints);
}