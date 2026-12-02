use aoc2026::{Chars, input};
use std::collections::HashMap;

const ORDER: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn main() {
    let chars: Chars<char> = input(2);

    let mut current = 'r';
    let mut steps = 0;

    let mut counter = HashMap::with_capacity(6);

    for c in chars.iter() {
        *counter.entry(c).or_insert(0) += 1;
        steps += distance(current, *c);
        current = *c;
    }

    let mut part2_current = 'r';
    let mut max_steps = counter.get(&'r').unwrap_or(&0) * 6;

    for c in "vbgyo".chars() {
        if let Some(amount) = counter.get(&c) {
            max_steps += distance(part2_current, c);

            if *amount > 1 {
                max_steps += (*amount - 1) * 6;
            }

            part2_current = c;
        }
    }

    println!("Puzzle Part 1: {steps}");
    println!("Puzzle Part 2: {max_steps}");
}

fn rank(c: char) -> i32 {
    ORDER.iter().position(|&x| x == c).expect("Invalid puzzle input") as i32
}

fn distance(current_char: char, other_char: char) -> i32 {
    if current_char == other_char {
        return 6;
    }

    if before(current_char, other_char) {
        rank(other_char) - rank(current_char)
    } else {
        rank('v') - rank(current_char) + rank(other_char) + 1
    }
}

fn before(current_char: char, other_char: char) -> bool {
    match other_char {
        'r' => false,
        'o' => current_char == 'r',
        'y' => ['r', 'o'].contains(&current_char),
        'g' => ['r', 'o', 'y'].contains(&current_char),
        'b' => ['r', 'o', 'y', 'g'].contains(&current_char),
        'v' => current_char != 'v',
        _ => panic!("Invalid puzzle input")
    }
}
