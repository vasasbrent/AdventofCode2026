use std::fs::File;
use std::io::BufReader;
use std::io::Lines;

const BLANK_CHAR: char = '?';

// Day 4 Puzzle Entry
pub fn day4(puzzle_num: u8, input: Lines<BufReader<File>>) -> usize {
    let mut total_ops: usize = 0;

    if puzzle_num == 1 {
        for line in input.map_while(Result::ok) {
            total_ops += get_ops_for_code(line);
            println!("");
        }
    } else {
        let mut full_string: String = "".to_owned();
        for line in input.map_while(Result::ok) {
            full_string.push_str(&line);
        }
        total_ops = get_ops_for_code(full_string);
    }

    total_ops
}

fn get_ops_for_code(code: String) -> usize {
    let code_len = code.len();
    let mut end: bool;
    let mut trial_pattern: Vec<char> = vec![BLANK_CHAR; code_len];

    for ops in 1..code_len {
        end = true;
        for (i, c) in code.chars().enumerate() {
            if c == BLANK_CHAR {
                continue;
            }

            let into_idx = i % ops;
            if trial_pattern[into_idx] != BLANK_CHAR && trial_pattern[into_idx] != c {
                end = false;
                break;
            } else {
                trial_pattern[into_idx] = c;
            }
        }

        if end {
            return ops;
        } else {
            for idx in 0..code_len {
                trial_pattern[idx] = BLANK_CHAR;
            }
        }
    }

    code_len
}
