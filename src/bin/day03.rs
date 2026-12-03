use aoc2026::{Grid, input};

fn main() {
    let grid: Grid = input(3);

    let mut squares = 0;
    let mut part2_squares = 0;

    let mut current_line_appearances = Vec::with_capacity(grid.width);

    for line_index in 0..grid.height {
        current_line_appearances.clear();

        for char_index in 0..grid.width {
            match grid.cells[xy_to_index(char_index, line_index, grid.width)] as char {
                '#' => {
                    // PART 1
                    for start_index in &current_line_appearances {
                        let length = char_index - start_index;
                        let other_line = line_index + length;
                        
                        if other_line < grid.height {
                            let bottom_left_index = xy_to_index(char_index, other_line, grid.width);
                            let bottom_right_index = xy_to_index(*start_index, other_line, grid.width);

                            match (grid.cells.get(bottom_left_index), grid.cells.get(bottom_right_index)) {
                                (Some(&b'#'), Some(&b'#')) => {
                                    // Part 2 would've also counted the squares from Part 1, but I wanted to keep the code in for the completion
                                    squares += 1;
                                },
                                _ => {}
                            }
                        }
                    }

                    current_line_appearances.push(char_index);

                    // PART 2
                    let distance_to_left = char_index;
                    let distance_to_bottom = grid.height - line_index;
                    
                    let mut angle = 0;

                    while angle <= distance_to_left && angle <= distance_to_bottom {
                        for square_length in 1..grid.width-distance_to_left {
                            let top_right_index = xy_to_index(char_index+square_length, line_index+angle, grid.width);
                            let bottom_left_index = xy_to_index(char_index-angle, line_index+square_length, grid.width);
                            let bottom_right_index = xy_to_index(char_index+square_length-angle, line_index+square_length+angle, grid.width);
                            
                            match (grid.cells.get(top_right_index), grid.cells.get(bottom_left_index), grid.cells.get(bottom_right_index)) {
                                (Some(&b'#'), Some(&b'#'), Some(&b'#')) => {
                                    part2_squares += 1;
                                },
                                _ => {}
                            }
                        }

                        angle += 1;
                    }
                },
                _ => {}
            }
        }
    }

    println!("Puzzle Part 1: {squares}");
    println!("Puzzle Part 1: {part2_squares}");
}

#[inline]
fn xy_to_index(x: usize, y: usize, width: usize) -> usize {
    y * width + x
}
