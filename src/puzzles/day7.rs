use std::fs::File;
use std::io::BufReader;
use std::io::Lines;
use std::collections::HashMap;

type NodeState = u8;
const AT: NodeState = 0;
const RELATIVE: NodeState = 1;
const BETWEEN: NodeState = 2;
const BEYOND: NodeState = 3;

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

    solve_map(shovel_map);

    let mut total_placed = 0;
    for item in shovel_map {
        if item.1.state == AT {
            //println!("{:?}", item);
            total_placed += 1;
        }
    }
    dbg!(total_placed);

    //dbg!(shovel_map);

    42
}

fn solve_map(shovel_map: &mut HashMap<String, MapNode>) {
    let mut loops: u16 = 0;
    loop {
        let mut all_placed: bool = true;
        let mut upd_type: NodeState = AT;
        let mut upd_key1: String = "".to_string();
        let mut upd_key2: String = "".to_string();
        let mut upd_coord: Coord = Coord { x: (0), y: (0) };

        // Search for a key which can be written
        for key in shovel_map.keys() {
            let node = shovel_map.get(key).unwrap();
            if node.state == AT {
                continue;
            } else if node.state == RELATIVE {
                let rel_node = shovel_map.get(&node.node1);
                match rel_node {
                    Some(r_n) => {
                        if r_n.state == AT {
                            upd_key1 = key.clone();
                            upd_coord.x = r_n.rel_pos.x + node.rel_pos.x;
                            upd_coord.y = r_n.rel_pos.y + node.rel_pos.y;
                            all_placed = false;
                            break;
                        }
                    },
                    None => { // backfill a relative hashmap entry from the current one
                        upd_type = RELATIVE;
                        upd_key1 = node.node1.clone();
                        upd_key2 = key.clone();
                        upd_coord.x = node.rel_pos.x * -1;
                        upd_coord.y = node.rel_pos.y * -1;
                        all_placed = false;
                        break;
                    },
                }
            } else if node.state == BETWEEN {
                let rel_node1 = shovel_map.get(&node.node1);
                let rel_node2 = shovel_map.get(&node.node2);
                match rel_node1 {
                    Some(r_n1) => {
                        match rel_node2 {
                            Some(r_n2) => {
                                if r_n1.state == AT && r_n2.state == AT {
                                    upd_key1 = key.clone();
                                    upd_coord.x = r_n1.abs_pos.x + r_n2.abs_pos.x;
                                    upd_coord.y = r_n1.abs_pos.y + r_n2.abs_pos.y;
                                    all_placed = false;
                                    break;
                                }
                            },
                            None => continue, // TODO, create BEYOND node
                        }
                    },
                    None => continue, // TODO, create BEYOND node
                }
            }
        }

        if all_placed || loops > 20000 {
            break;
        } else {
            loops += 1;
            let upd_node = shovel_map.get_mut(&upd_key1);
            match upd_node {
                Some(node) => {
                    node.abs_pos = upd_coord;
                    node.state = upd_type;
                },
                None => {
                    shovel_map.insert(upd_key1,
                        MapNode {
                            state: (upd_type),
                            abs_pos: (Coord { x: (0), y: (0) }),
                            rel_pos: (upd_coord),
                            node1: (upd_key2),
                            node2: ("".to_string()),
                        }
                    );
                },
            }

        }
    }
}

fn parse_input(input: Lines<BufReader<File>>, shovel_map: &mut HashMap<String, MapNode>) {
    for line in input.map_while(Result::ok) {
        if line == "" {
            continue;
        }

        // Route different types of lines to dedicated helper functions
        if line.contains(BETWEEN_KEY) {
            add_between(line, shovel_map);
        } else if line.contains(AT_KEY) {
            add_absolute(line, shovel_map);
        } else if line.contains(RELATIVE_KEY) {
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
