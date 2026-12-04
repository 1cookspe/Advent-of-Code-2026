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
    let instructions: Vec<char> = program.chars().collect();
    let mut current_char: char = 'r';    // starts at r

    let mut used_indices: Vec<usize> = Vec::new();

    let new_waypoints = HashMap::from([
        (0, 'r'),
        ('o', 1),
        ('y', 2),
        ('g', 3),
        ('b', 4),
        ('v', 5)
    ]);

    for k in 0..instructions.len() {
        // Loop through options and find the maximum distance
        for (i, &c) in instructions.iter().enumerate() {
            if !used_indices.contains(&i) {
                // Compute the distance from current char to character
                let mut dist: i32 = waypoints[&c] - waypoints[&current_char];
                if dist < 1 {
                    dist += waypoints.len() as i32;
                }
            }
        }
    }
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

    // let instructions = program.chars();
    // let mut current_char: char = 'r';    // starts at r

    // let mut distance = 0;

    // // Loop through each character
    // for c in instructions {
    //     // Get difference between c and current char
    //     if waypoints.contains_key(&c) && waypoints.contains_key(&current_char) {
    //         let mut diff: i32 = waypoints[&c] - waypoints[&current_char];
    //         // If diff is less than 1, then we will add the length of waypoints to it
    //         if diff < 1 {
    //             diff += waypoints.len() as i32;
    //         }
    //         distance += diff;
    //     }
    //     // update the current char
    //     current_char = c;
    // }
    // println!("{distance}");
}