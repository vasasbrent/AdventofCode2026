use std::fs::File;
use std::io::BufReader;
use std::io::Lines;

#[derive(Debug)]
struct Forest {
    is_tree: Vec<Vec<bool>>,
    width: isize,
    height: isize,
}

#[derive(Debug)]
struct Position {
    row: isize,
    col: isize,
}

const TREE_CHAR: char = '#';
const BOT_LEFT_IDX: u8 = 0;
const BOT_RGHT_IDX: u8 = 1;
const DONE_POS: isize = -1;

// Day 3 Puzzle Entry
pub fn day3(puzzle_num: u8, input: Lines<BufReader<File>>) -> usize {
    // Read puzzle input into Forest struct
    let forest = create_forest(input);
    let mut anch_pos = Position{ row: (0), col: (-1) };
    let mut num_squares: usize = 0;

    loop {
        find_next_tree(&forest, &mut anch_pos, 0);
        if is_done(&anch_pos) {
            break;
        }

        if anch_pos.col >= forest.width - 1 {
            continue;
        }

        let mut curs_pos = Position{ row: (anch_pos.row), col: (anch_pos.col) };
        loop {
            find_next_tree(&forest, &mut curs_pos, anch_pos.col + 1);
            if is_done(&curs_pos) || (puzzle_num == 1 && curs_pos.row != anch_pos.row) {
                break;
            }

            let bot_left: Position = get_bottom_corner(&anch_pos, &curs_pos, BOT_LEFT_IDX);
            let bot_rght: Position = get_bottom_corner(&anch_pos, &curs_pos, BOT_RGHT_IDX);

            // Do not test squares not encapsulated by the forest
            if bot_rght.row >= forest.height || bot_left.col < 0{
                continue;
            }
            // TODO: Optimization for puzzle_num == 2

            // Do we have a square cornered by trees?
            if forest.is_tree[bot_left.row as usize][bot_left.col as usize] &&
               forest.is_tree[bot_rght.row as usize][bot_rght.col as usize] {
                   num_squares += 1;
            }
        }
    }

    num_squares
}



/************** Helper Functions ****************/

fn is_done(cursor: &Position) -> bool {
    if cursor.row == DONE_POS && cursor.col == DONE_POS {
        return true;
    }

    false
}

fn advance_cursor(forest: &Forest, cursor: &mut Position, min_col: isize) {
    if cursor.col < forest.width - 1 {
        cursor.col += 1;
    } else {
        cursor.col = min_col;
        cursor.row += 1;
    }
}

fn find_next_tree(forest: &Forest, cursor: &mut Position, min_col: isize) {
    advance_cursor(&forest, cursor, min_col);

    if cursor.row >= forest.height {
        cursor.row = -1;
        cursor.col = -1;
        return;
    } else if forest.is_tree[cursor.row as usize][cursor.col as usize] {
        return;
    } else {
        find_next_tree(&forest, cursor, min_col);
    }
}

/// Calculates and returns the coordinates of the bottom squares given the top two
/// top_left: Position - position of the top left corner of the square
/// top_rght: Position - position of the top right corner of the square
/// which: u8 - BOT_LEFT_IDX to calculate bottom left corner, BOT_RGHT_IDX to calculate bottom right
fn get_bottom_corner(anch_pos: &Position, curs_pos: &Position, which: u8) -> Position {
    let mut position = Position{ row: (0), col: (0) };
    if which == BOT_LEFT_IDX {
        // Do bottom left position
        position.row = anch_pos.row + (curs_pos.col - anch_pos.col);
        position.col = anch_pos.col - (curs_pos.row - anch_pos.row);
    } else if which == BOT_RGHT_IDX {
        // Do bottom right position
        position.row = curs_pos.row + (curs_pos.col - anch_pos.col);
        position.col = curs_pos.col - (curs_pos.row - anch_pos.row);
    } else {
        println!("Provided corner {which} invalid.");
    }

    position
}

fn create_forest(input: Lines<BufReader<File>>) -> Forest {
    let mut forest: Forest = Forest { is_tree: (vec![vec![]]), width: (0), height: (0) };
    for (row, line) in input.map_while(Result::ok).enumerate() {
        // Account for first row which has already been created but not populated
        if forest.width == 0 {
            forest.width = line.len() as isize;
            forest.is_tree[row] = vec![false; forest.width as usize];
        }

        // Find our trees
        for (col, character) in line.chars().enumerate() {
            if character == TREE_CHAR {
                forest.is_tree[row][col] = true;
            }
        }

        // Account for our growing forest
        forest.height += 1;

        // Add a row ahead of the next loop
        forest.is_tree.push(vec![false; forest.width as usize]);
    }

    forest.is_tree[forest.height as usize].pop();

    forest
}
