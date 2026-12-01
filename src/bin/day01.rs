use aoc2026::{Lines, input};
use std::collections::HashMap;

fn main() {
    let nums: Lines<i32> = input(1);

    let mut map = HashMap::new();

    for num in nums.iter() {
        *map.entry(*num).or_insert(1) += 1;
    }

    let mut vec = map.iter().collect::<Vec<_>>();
    vec.sort_by(|a, b| b.1.cmp(a.1));

    println!("Puzzle Part 1: {:?}", vec[0].0 * vec[1].0 * vec[2].0);
    println!("Puzzle Part 2: {:?}", vec[vec.len()-1].0 * vec[vec.len()-2].0 * vec[vec.len()-3].0);
}
