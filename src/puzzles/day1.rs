use std::fs::File;
use std::io::BufReader;
use std::io::Lines;
use std::cmp::Reverse;

#[derive(Debug)]
struct NumCount {
    num: usize,
    count: u32,
}

pub fn day1(puzzle_num: u8, input: Lines<BufReader<File>>) -> usize {
    if puzzle_num < 1 || puzzle_num > 2 {
        return 0;
    }

    let mut v: Vec<NumCount> = vec![];

    // Iterate over lines in the file
    for line in input.map_while(Result::ok) {
        let line_val = line.parse::<usize>().unwrap(); // TODO: make robust to empty lines
        let index = v.iter().position(|i| line_val == i.num);
        match index {
            Some(x) => v[x].count += 1,
            None    => v.push(NumCount { num: (line_val), count: (1) }),
        }
    }


    // Sort by count of each number, reverse for second puzzle
    if puzzle_num == 1 {
        v.sort_by_key(|i| i.count);
    } else {
        v.sort_by_key(|i| Reverse(i.count));
    }


    // multiply top 3 and return
    let mut ret_val: usize = v.pop().unwrap().num;
    for _ign in 1..3 {
        ret_val *= v.pop().unwrap().num;
    }

    return ret_val;
}
