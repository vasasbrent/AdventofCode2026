use std::env;
use crate::puzzles::day1::day1;

pub mod puzzles;

fn main() {
    let args: Vec<String> = env::args().collect();
    //dbg!(&args);
    //dbg!(&args[1]);
    let puzzle_day: u8 = args[1].parse::<u8>().unwrap(); // AoC Day
    let puzzle_num: u8 = args[2].parse::<u8>().unwrap(); // Puzzle within Day
    match puzzle_day {
        1 => println!("Day 1 Puzzle Result: {}", day1(puzzle_num, "input_day1.txt")),
        _ => println!("Unexpected Day {puzzle_day}"),
    }

    //println!("Hello, world!");
}
