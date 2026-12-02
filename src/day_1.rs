use std::fs;
use std::collections::HashMap;
use std::collections::BinaryHeap;

// fn part_1(priority_counts: &mut BinaryHeap<(u16, u16)>) -> u32 {

//     // Pop off the top 3 numbers
//     let mut top_product: u32 = 1;
//     for _i in 0..3 {
//         let (count, id) = priority_counts.pop().unwrap();
//         println!("{id} has count {count}");
//         top_product *= id as u32;
//     }

//     top_product
// }

// fn part_2(priority_counts: &mut BinaryHeap<(u16, u16)>) -> u32 {
//     for (item, val) in priority_counts.into_sorted_vec() {
//         println!("{item}, {val}");
//     }
//     1
// }

fn main() {
    // Get IDs from text file
    let ids: Vec<u16> = fs::read_to_string("data/day_1.txt")
        .unwrap()
        .lines()
        .map(|l| l.trim().parse().unwrap())
        .collect();

    // Create hashmap to store the number of counts per ID
    let mut count_map: HashMap<u16, u16> = HashMap::new();
    // Loop through each id and increment its count in the hashmap
    for id in ids {
        // println!("{id}");
        // Increment count of this ID
        let count = count_map.entry(id).or_insert(0);
        *count += 1;
    }
    // Create priority queue to sort by counts
    let mut priority_counts = BinaryHeap::new();
    for (id, count) in count_map {
        priority_counts.push((count, id));
    }

    let priority_counts_vec: Vec<(u16, u16)> = priority_counts.into_sorted_vec();

    // Get part 1 result
    let mut part_1_result: u32 = 1;
    for i in 0..3 {
        let (_count, id) = priority_counts_vec[priority_counts_vec.len()-1-i];
        // println!("{count}, {id}");
        part_1_result *= id as u32;
    }
    println!("{part_1_result}");

    // Get part 1 result
    let mut part_2_result: u32 = 1;
    for i in 0..3 {
        let (count, id) = priority_counts_vec[i];
        println!("{count}, {id}");
        part_2_result *= id as u32;
    }
    println!("{part_2_result}");
    
}