use aoc2026::{Lines, input};


fn main() {
    let lines: Lines<String> = input(4);

    let mut total_instructions = 0;
    
    for line in lines.iter() {
        total_instructions += check_line(line);
    }

    println!("Puzzle Part 1: {total_instructions}");

    let single_line = lines.join("");
    let part2_instructions = check_line(&single_line);

    println!("Puzzle Part 2: {part2_instructions}");
}

fn check_line(line: &String) -> usize {
    for current_instructions in 1..=line.len() {
        let mut instructions = vec!['?'; current_instructions];
        let mut valid = true;

        for (word_index, c) in line.chars().enumerate() {
            let instructions_index = word_index % current_instructions;

            if instructions[instructions_index] != '?' && c != '?' && instructions[instructions_index] != c {
                valid = false;
                break;
            } else if instructions[instructions_index] == '?' && c != '?' {
                instructions[instructions_index] = c;
            }
        }

        if valid {
            return current_instructions;
        }
    }

    usize::MAX
}
