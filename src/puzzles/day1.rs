use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;
use std::cmp::Reverse;

#[derive(Debug)]
struct NumCount {
    num: u64,
    count: u32,
}

pub fn day1(puzzle_num: u8, input: &str) -> u64 {
    if puzzle_num < 1 || puzzle_num > 2 {
        return 0;
    }

    let mut v: Vec<NumCount> = vec![];

    // read file
    if let Ok(lines) = read_lines(input) {
        // Iterate over lines in the file
        for line in lines.map_while(Result::ok) {
            let line_val = line.parse::<u64>().unwrap(); // TODO: make robust to empty lines
            let index = v.iter().position(|i| line_val == i.num);

            match index {
                Some(x) => v[x].count += 1,
                None    => v.push(NumCount { num: (line_val), count: (1) }),
            }
        }
    } else {
        println!("Could not read file!");
        return 0;
    }

    // Sort by count of each number, reverse for second puzzle
    if puzzle_num == 1 {
        v.sort_by_key(|i| i.count);
    } else {
        v.sort_by_key(|i| Reverse(i.count));
    }


    // multiply top 3 and return
    let mut ret_val: u64 = v.pop().unwrap().num;
    for _ign in 1..3 {
        ret_val *= v.pop().unwrap().num;
    }

    return ret_val;
}

// The output is wrapped in a Result to allow matching on errors.
// Returns an Iterator to the Reader of the lines of the file.
fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where P: AsRef<Path>, {
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}
