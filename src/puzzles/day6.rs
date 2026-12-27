use std::fs::File;
use std::io::BufReader;
use std::io::Lines;
use colored::Colorize;

#[derive(Debug, Clone)]
struct GridItem {
    id: u32,
    neighbor_ids: Vec<u32>,
    row: usize,
    col: usize,
    placed: bool,
}

impl GridItem {
    fn is_corner(&mut self) -> bool {
        if self.neighbor_ids.len() == 2 {
            return true;
        }

        false
    }

    fn is_edge(&mut self) -> bool {
        if self.neighbor_ids.len() == 3 {
            return true;
        }

        false
    }
}

pub fn day6(puzzle_num: u8, input: Lines<BufReader<File>>) -> u32 {
    // Parse puzzle input into our internal data structure (a vector of IDs with a neighbor ID list)
    let grid_list: &mut Vec<GridItem> = &mut vec![];
    for line in input.map_while(Result::ok) {
        if line == "" {
            continue;
        }

        grid_list.push(parse_line(line));
    }

    // Given information is incomplete, populate entire grid based on given information
    populate_backlinks(grid_list);
    let grid_size: usize = usize::isqrt(grid_list.len());

    // Sort out the coortinates of each grid item in our arbitrary coordinate system
    calculate_coordinates(grid_list, grid_size);

    if puzzle_num == 1 {
        // Puzzle 1 calls for the ID of the "light" in the very middle of the "grid"
        return grid_list[grid_list.len() / 2].id;
    }

    for (idx, item) in grid_list.iter().enumerate() {
        if (item.id >= 1 && item.id <= 3) || item.id == 2026 {
            print!("{:>4} ", item.id.to_string().black().on_white());
        } else {
            print!("{:04} ", item.id);
        }

        if ((idx + 1) % grid_size) == 0 { println!("") }
    }
    // Part 2 is some sort of translation with IDs 1, 2, and 3 in our arranged grid.
    // Need to understand before executing.

    42
}

fn calculate_coordinates(grid_list: &mut Vec<GridItem>, grid_size: usize) {
    // find a corner, that bad boy is (0,0)
    let mut curr_index = 0;
    for idx in 0..grid_list.len() {
        if grid_list[idx].is_corner() {
            curr_index = idx;
            break;
        }
    }


    for row in 0..grid_size {
        let row_start_index: usize = curr_index; // record row start for when we need to proceed to the next
        for col in 0..grid_size {
            // We've now placed and accounted for the Item at curr_index
            grid_list[curr_index].row = row;
            grid_list[curr_index].col = col;
            grid_list[curr_index].placed = true;

            let curr_keep = curr_index; // Needed for the
            for neigh_idx in 0..grid_list[curr_index].neighbor_ids.len() {
                let test_index = grid_list.iter().position(|i| grid_list[curr_keep].neighbor_ids[neigh_idx] == i.id).unwrap();

                if grid_list[test_index].placed {
                    continue;
                }

                // If we have two placed neighbors we've arrived
                if num_neighbors_placed(grid_list, test_index) == 2 {
                    curr_index = test_index;
                    break;
                }
                else if grid_list[test_index].is_edge() || grid_list[test_index].is_corner() {
                    // or if we've discovered an edge or a corner (TODO: this is definitely necessary but I'm not explaining it well atm)
                    curr_index = test_index;
                    // no break because progressing to the next column has priority
                }
            }
        }

        // start the next row with the unplaced neighbor GridItem to the previous row zeroth index
        for neigh_idx in 0..grid_list[row_start_index].neighbor_ids.len() {
            let test_index = grid_list.iter().position(|i| grid_list[row_start_index].neighbor_ids[neigh_idx] == i.id).unwrap();
            if (grid_list[test_index].is_edge() || grid_list[test_index].is_corner()) && !grid_list[test_index].placed {
                curr_index = test_index;
                break;
            }
        }
    }

    grid_list.sort_unstable_by_key(|item| (item.row, item.col));


}

fn num_neighbors_placed(grid_list: &mut Vec<GridItem>, index: usize) -> u32 {
    let mut num_neighbors: u32 = 0;

    for neigh_idx in 0..grid_list[index].neighbor_ids.len() {
        let test_index = grid_list.iter().position(|i| grid_list[index].neighbor_ids[neigh_idx] == i.id).unwrap();
        if grid_list[test_index].placed {
            num_neighbors = num_neighbors + 1;
        }
    }

    num_neighbors
}

//fn test_idx_for_placement(grid_list: &mut Vec<GridItem>, test_index: usize) {
//    if grid_list[test_index].is_corner() || grid_list[test_index].is_edge() {
//        if
//    }
//}

fn populate_backlinks(grid_list: &mut Vec<GridItem>) {
    for idx1 in 0..grid_list.len() {
        for idx2 in 0..grid_list[idx1].neighbor_ids.len() {
            // get index where the neighbor id lives in the main list
            let index = grid_list.iter().position(|i| grid_list[idx1].neighbor_ids[idx2] == i.id);
            let new_id: u32 = grid_list[idx1].id;
            match index {
                Some(x) => {
                    if !grid_list[x].neighbor_ids.contains(&grid_list[idx1].id) {
                        //println!("Found {} needed to be added to {} neighbor list.", grid_list[idx1].id, grid_list[x].id);
                        grid_list[x].neighbor_ids.push(new_id);
                    }
                },
                None => {
                    //println!("Could not find neighbor ID {} in main grid list! Adding.", grid_list[idx1].neighbor_ids[idx2]);
                    grid_list.push(GridItem {
                        id: (grid_list[idx1].neighbor_ids[idx2]),
                        neighbor_ids: (vec![new_id]),
                        row: (0),
                        col: (0),
                        placed: (false), });
                },
            }
        }
    }
}

fn parse_line(line: String) -> GridItem {
    let mut first_split = line.split('-');
    let id: u32 = first_split.next().unwrap().parse().unwrap();

    let mut grid_item = GridItem{
        id: (id),
        neighbor_ids: (vec![]),
        row: (0),
        col: (0),
        placed: (false), };

    let second_string = first_split.next().unwrap().to_string();
    let second_split = second_string.split(',');
    for link_id in second_split {
        grid_item.neighbor_ids.push(link_id.to_string().parse().unwrap());
    }

    grid_item
}
