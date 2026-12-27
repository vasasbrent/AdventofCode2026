use std::env;
//use std::fmt::format;
use std::io::{self, BufRead};
use std::path::Path;
use std::fs::File;
use crate::puzzles::day1::day1;
use crate::puzzles::day2::day2;

pub mod puzzles;

fn main() {
    let args: Vec<String> = env::args().collect();

    let puzzle_day: u8 = args[1].parse::<u8>().unwrap(); // AoC Day
    let puzzle_num: u8 = args[2].parse::<u8>().unwrap(); // Puzzle within Day

    let lines = read_lines(format!("input_day{puzzle_day}.txt"));

    if lines.is_err() {
        println!("Could not read file!");
        return;
    }

    match puzzle_day {
        1 => println!("Day 1 Puzzle Result: {}", day1(puzzle_num, lines.unwrap())),
        2 => println!("Day 2 Puzzle Result: {}", day2(puzzle_num, lines.unwrap(), String::from("roygbv"))),
        _ => println!("Unexpected Day {puzzle_day}"),
    }
}

// The output is wrapped in a Result to allow matching on errors.
// Returns an Iterator to the Reader of the lines of the file.
fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where P: AsRef<Path>, {
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}
