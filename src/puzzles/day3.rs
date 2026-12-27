use std::fs::File;
use std::io::BufReader;
use std::io::Lines;

// read input into two dimensional vector of forest square instances
// has_tree: bool
// maybe a surrounding forest struct? for bounding search/optimization
// width: usize
// height: usize

// for tree found in row, search for additional trees in row
// when found, measure distance, note columns, check if trees that distance down
// stop searching for trees in row when distance reached where there are not enough rows below to allow for a square

struct Forest {
    forest: Vec<bool>,
    width: isize,
    height: isize,
}

struct Position {
    row: isize,
    col: isize,
}

// Day 3 Puzzle Entry
pub fn day3(puzzle_num: u8, input: Lines<BufReader<File>>) -> usize {
    // Read puzzle input into Forest struct
    42
}



/************** Helper Functions ****************/

/// Calculates and returns the coordinates of the bottom squares given the top two
/// top_left: Position - position of the top left corner of the square
/// top_rght: Position - position of the top right corner of the square
/// which: u8 - 0 to calculate bottom left corner, 1 to calculate bottom right
fn get_bottom_corner() -> Position {

    Position{ row: (0), col: (0) }
}
