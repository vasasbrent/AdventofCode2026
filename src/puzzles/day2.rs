use std::fs::File;
use std::io::BufReader;
use std::io::Lines;
use std::usize::MAX;

#[derive(Debug)]
struct Pattern {
    current_char: char,
    pattern: String,
}

#[derive(Debug)]
struct CharCount {
    character: char,
    count: usize,
}

pub fn day2(puzzle_num: u8, input: Lines<BufReader<File>>, pattern: String) -> usize {
    if puzzle_num < 1 || puzzle_num > 2 {
        println!("Puzzle number {} unexpected", puzzle_num);
        return 0;
    }

    let pattern_len = &pattern.len();
    let mut pattern_tracker = Pattern { current_char: (pattern.chars().next().unwrap()), pattern: (pattern) };
    let mut v: Vec<CharCount> = vec![];

    let mut total_steps: usize = 0;

    if puzzle_num == 1 {
        // one char at a time from the input
        for line in input.map_while(Result::ok) {
            for c in line.chars() {
                total_steps += steps_to_target(c, &pattern_tracker);
                pattern_tracker.current_char = c;
            }
        }
    } else {
        // Gather counts for all characters
        for line in input.map_while(Result::ok) {
            for c in line.chars() {
                let index = v.iter().position(|i| c == i.character);
                match index {
                    Some(x) => v[x].count += 1,
                    None    => v.push(CharCount { character: (c), count: (1) }),
                }
            }
        }

        dbg!(&v);
        while true {
            // find char most distant from current char which is present in vector and has an associated count
            let dist_char: char = find_most_distant_present_char(&v, &pattern_tracker);

            // Exit if we're out of characters to deal with
            if dist_char == '\0' {
                break;
            }
            // find distance to furthest color present in vector from current color
            println!("Adding distance from current char {} to distant char {dist_char}", pattern_tracker.current_char);
            print!("Total Steps {total_steps} => ");
            total_steps += steps_to_target(dist_char, &pattern_tracker);
            println!("{total_steps}");
            // Account for total number of that color
            let index = v.iter().position(|i| dist_char == i.character);
            match index {
                Some(x) => {
                    println!("Adding iterations between {} instances of letter {}", v[x].count, v[x].character);
                    print!("Total Steps {total_steps} => ");
                    total_steps += (v[x].count - 1) * pattern_len;
                    println!("{total_steps}");
                    v[x].count = 0;
                    pattern_tracker.current_char = dist_char;
                },
                None => {
                    println!("Could not find char {dist_char}, exiting!");
                    break;
                },
            }
        }
    }

    total_steps
}

fn steps_to_target(target: char, pattern_tracker: &Pattern) -> usize {
    let mut steps: usize = 0;
    let mut at_curr_char: bool = false;
    let curr_char = pattern_tracker.current_char;

    for c in pattern_tracker.pattern.chars().cycle() {
        if at_curr_char != true {
            if c != curr_char {
            } else if c == curr_char {
                at_curr_char = true;
            }
            continue;
        }

        steps += 1;

        if c == target {
            break;
        }
    }

    steps
}

fn find_most_distant_present_char(char_vec: &Vec<CharCount>, pattern: &Pattern) -> char {
    let mut steps: usize;
    let mut max_steps: usize = 0;
    let mut ret_char: char = '\0';

    for item in char_vec.iter() {
        if item.count == 0 {
            continue;
        }

        steps = steps_to_target(item.character, pattern);
        if steps > max_steps {
            max_steps = steps;
            ret_char = item.character;
        }
    }

    ret_char
}
