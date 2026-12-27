use std::fs::File;
use std::io::BufReader;
use std::io::Lines;
use std::collections::HashMap;

type NodeState = u8;
const AT: NodeState = 0;
const RELATIVE: NodeState = 1;
const BETWEEN: NodeState = 2;

const AT_KEY: &str = "is at";
const RELATIVE_KEY: &str = "is";
const BETWEEN_KEY: &str = "is between";

#[derive(Debug)]
struct Coord {
    x: isize,
    y: isize,
}

#[derive(Debug)]
struct MapNode {
    state: NodeState,
    abs_pos: Coord,
    rel_pos: Coord,
    node1: String,
    node2: String,
}

pub fn day7(puzzle_num: u8, input: Lines<BufReader<File>>) -> u32 {
    println!("Hello Day 7!");

    let shovel_map: &mut HashMap<String, MapNode> = &mut HashMap::new();
    parse_input(input, shovel_map);
    dbg!(shovel_map);
    // Parse input list line by line, adding a new entry to a hashmap for each encountered ID
    //   Need a data structure that can capture "at", "relative position", and "between position"
    //   at: absolute coordinates, no more work needed
    //   relative: relative coordinates, check if referenced position has an absolute position
    //     could do this recursively until reaching a base case...we'll call this extra credit
    //   between: relative coordinates to two others, check if both positions have absolute positions

    42
}

fn parse_input(input: Lines<BufReader<File>>, shovel_map: &mut HashMap<String, MapNode>) {
    for line in input.map_while(Result::ok) {
        if line == "" {
            continue;
        }

        // Route different types of lines to dedicated helper functions
        if line.contains(BETWEEN_KEY) {
            // do between
            add_between(line, shovel_map);
        } else if line.contains(AT_KEY) {
            // do absolute
            add_absolute(line, shovel_map);
        } else if line.contains(RELATIVE_KEY) {
            // do relative
            add_relative(line, shovel_map);
        } else {
            panic!("ERROR: Line without known type encountered, exiting");
        }
    }
}

fn add_absolute(line: String, shovel_map: &mut HashMap<String, MapNode>) {
    let mut first_split = line.split(' ');
    let id: &str = first_split.next().unwrap();

    let mut dut: &str = "";
    loop {
        if dut.contains(',') { break }
        dut = first_split.next().unwrap();
    }

    let mut second_split = dut.split(',');

    shovel_map.insert(id.to_string(),
        MapNode {
            state: (AT),
            abs_pos: (Coord { x: (second_split.next().unwrap().parse().unwrap()),
                              y: (second_split.next().unwrap().parse().unwrap()) }),
            rel_pos: (Coord { x: (0), y: (0) }),
            node1: ("".to_string()),
            node2: ("".to_string()),
        }
    );
}

fn add_between(line: String, shovel_map: &mut HashMap<String, MapNode>) {
    let mut first_split = line.split(' ');
    let id: &str = first_split.next().unwrap();

    let mut between_nodes: Vec<String> = vec![];
    for item in first_split.by_ref() {
        if is_node_id(item) {
            between_nodes.push(item.to_string());
        }
    }

    shovel_map.insert(id.to_string(),
        MapNode {
            state: (BETWEEN),
            abs_pos: (Coord { x: (0), y: (0) }),
            rel_pos: (Coord { x: (0), y: (0) }),
            node1: (between_nodes.pop().unwrap()),
            node2: (between_nodes.pop().unwrap()),
        }
    );
}

fn is_node_id(item: &str) -> bool {
    for c in item.chars() {
        if !c.is_ascii_uppercase() {
            return false;
        }
    }

    true
}

fn add_relative(line: String, shovel_map: &mut HashMap<String, MapNode>) {
    let mut first_split = line.split(' ');
    let id: &str = first_split.next().unwrap();

    let mut dut: &str = "";
    loop {
        if dut.contains(',') { break }
        dut = first_split.next().unwrap();
    }

    let mut second_split = dut.split(',');

    dut = first_split.next().unwrap();
    loop {
        if !dut.contains("from") { break }
        dut = first_split.next().unwrap();
    }

    shovel_map.insert(id.to_string(),
        MapNode {
            state: (RELATIVE),
            abs_pos: (Coord { x: (0), y: (0) }),
            rel_pos: (Coord { x: (second_split.next().unwrap().parse().unwrap()),
                              y: (second_split.next().unwrap().parse().unwrap()) }),
            node1: (dut.to_string()),
            node2: ("".to_string()),
        }
    );
}
