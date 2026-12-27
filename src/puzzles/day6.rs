use core::num;
use std::fs::File;
use std::io::BufReader;
use std::io::Lines;
use std::process::id;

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

pub fn day6(puzzle_num: u8, input: Lines<BufReader<File>>) -> usize {
    // digest list of connections one line at a time
    // populate "backlinks" as we go
    // Once done, corners will have two connections
    // Start from one and build out the grid
    if puzzle_num == 1 {
        // do nothing until part two started
    }

    let grid_list: &mut Vec<GridItem> = &mut vec![];
    for line in input.map_while(Result::ok) {
        if line == "" {
            continue;
        }

        grid_list.push(parse_line(line));
    }

    populate_backlinks(grid_list);
    let grid_size: usize = usize::isqrt(grid_list.len());

    generate_grid(grid_list, grid_size);

    42
}

fn generate_grid(grid_list: &mut Vec<GridItem>, grid_size: usize) {
    // all rows will have one GridItem with N neighbors, a series of GridItems with N+1 neighbors, then a final Item with N neighbors

    // find a corner, that bad boy is (0,0), record the number of neighbors
    let mut curr_index = 0;
    for idx in 0..grid_list.len() {
        if grid_list[idx].is_corner() {
            curr_index = idx;
            break;
        }
    }

    //curr_index = grid_list.iter().position(|i| grid_list[origin_index].neighbor_ids[0] == i.id).unwrap();
    for row in 0..grid_size {
        let row_start_index: usize = curr_index;
        //dbg!(row_start_index);
        for col in 0..grid_size {
            grid_list[curr_index].row = row;
            grid_list[curr_index].col = col;
            grid_list[curr_index].placed = true;

            if grid_list[curr_index].id == 2026 ||
                grid_list[curr_index].id == 1 ||
                grid_list[curr_index].id == 2 ||
                grid_list[curr_index].id == 3 {
                dbg!(&grid_list[curr_index]);
            }

            let curr_keep = curr_index;
            for neigh_idx in 0..grid_list[curr_index].neighbor_ids.len() {
                let test_index = grid_list.iter().position(|i| grid_list[curr_keep].neighbor_ids[neigh_idx] == i.id).unwrap();
                if grid_list[test_index].placed {
                    continue;
                }

                if num_neighbors_placed(grid_list, test_index) == 2 {
                    curr_index = test_index;
                    break;
                } else if grid_list[test_index].is_edge() || grid_list[test_index].is_corner() {
                    curr_index = test_index;
                }
            }
        }
        // find the !placed neighbor of the row start index
        //dbg!(row_start_index);
        for neigh_idx in 0..grid_list[row_start_index].neighbor_ids.len() {
            let test_index = grid_list.iter().position(|i| grid_list[row_start_index].neighbor_ids[neigh_idx] == i.id).unwrap();
            if (grid_list[test_index].is_edge() || grid_list[test_index].is_corner()) && !grid_list[test_index].placed {
                curr_index = test_index;
                break;
            }
        }
    }

    grid_list.sort_unstable_by_key(|item| (item.row, item.col));

    dbg!(&grid_list[grid_list.len() / 2]);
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
