use std::collections::{HashMap as StdHashMap, HashSet as StdHashSet};
use std::hash::{BuildHasherDefault, DefaultHasher};

pub type DeterministicHasher = BuildHasherDefault<DefaultHasher>;
pub type HashMap<K, V> = StdHashMap<K, V, DeterministicHasher>;
pub type HashSet<T> = StdHashSet<T, DeterministicHasher>;

use common::{get_input_file, read_from_file};

fn next_number(line: &[u8], position: usize) -> (u32, usize) {
    let mut accumulator = 0u32;
    let mut position = position;
    while position < line.len() && line[position] <= b'9' && line[position] >= b'0' {
        accumulator = (accumulator * 10) + ((line[position] - b'0') as u32);
        position += 1;
    }
    (accumulator, position)
}

type AdjacencyList = HashMap<u32, HashSet<u32>>;

fn remove_node(adjacency_list: &mut AdjacencyList, node: u32) {
    let other_links = adjacency_list
        .remove(&node)
        .expect("Already found to have this");
    for link in other_links {
        adjacency_list
            .get_mut(&link)
            .expect("Must have the other side of this link")
            .remove(&node);
    }
}

fn remove_outer_ring(adjacency_list: &mut AdjacencyList) {
    let mut outer_ring: Vec<u32> = vec![];

    for (node, adjacent_nodes) in adjacency_list.iter() {
        if adjacent_nodes.len() < 4 {
            outer_ring.push(*node);
        }
    }

    for node in &outer_ring {
        remove_node(adjacency_list, *node);
    }
}

fn build_adjacency_list(lines: &[String]) -> AdjacencyList {
    let mut adjacency_list: AdjacencyList = HashMap::default();
    for line in lines {
        let line = line.as_bytes();
        let (node, dash_position) = next_number(line, 0);
        assert_eq!(line[dash_position], b'-');
        let mut position = dash_position + 1;

        while position < line.len() {
            let (adjacent_node, new_position) = next_number(line, position);
            position = new_position + 1;
            adjacency_list
                .entry(node)
                .or_insert(HashSet::default())
                .insert(adjacent_node);
            adjacency_list
                .entry(adjacent_node)
                .or_insert(HashSet::default())
                .insert(node);
        }
    }
    adjacency_list
}

fn find_central_node(adjacency_list: &mut AdjacencyList) -> u32 {
    while adjacency_list.len() > 1 {
        remove_outer_ring(adjacency_list);
    }

    let mut final_nodes = adjacency_list.into_iter().collect::<Vec<_>>();

    let (final_node, links) = final_nodes.pop().expect("Already checked");

    assert!(links.is_empty());
    *final_node
}

fn find_corner(adjacency_list: &AdjacencyList) -> u32 {
    for (node, adjacent_nodes) in adjacency_list.iter() {
        if adjacent_nodes.len() == 2 {
            return *node;
        }
    }
    panic!("Must have corner");
}

fn main() -> std::io::Result<()> {
    let filepath = get_input_file()?;
    let raw_lines = read_from_file(&filepath)?;

    println!("Found {} lines", raw_lines.len());

    // So many hashsets is not efficient for 4 numbers max, but fine for now
    let adjacency_list: AdjacencyList = build_adjacency_list(&raw_lines);

    let final_node = find_central_node(&mut adjacency_list.clone());
    println!("Central node: {final_node}");

    // Need to actually build the grid out
    let mut grid: Vec<Vec<Option<u32>>> = vec![vec![None; 100]; 100];
    let mut placed: HashSet<u32> = HashSet::default();
    // Find a corner to start with

    let corner = find_corner(&adjacency_list);
    grid[0][0] = Some(corner);
    placed.insert(corner);
    // println!("placed {corner} at ({}, {})", 0, 0);

    // Programmatically place on the diagonal

    let corner_links = adjacency_list
        .get(&corner)
        .expect("I know it's there")
        .iter()
        .copied()
        .collect::<Vec<u32>>();
    grid[1][0] = Some(corner_links[0]);
    // println!("placed {} at ({}, {})", corner_links[0], 1, 0);
    placed.insert(corner_links[0]);
    grid[0][1] = Some(corner_links[1]);
    placed.insert(corner_links[1]);
    // println!("placed {} at ({}, {})", corner_links[1], 0, 1);

    for index in 2..100usize {
        let mut row = index - 1;
        let mut col = 1usize;

        loop {
            // println!(
            //     "Corner to check: ({row}, {col}) ({}, {}) and ({}, {})",
            //     row - 1,
            //     col,
            //     row,
            //     col - 1
            // );
            let above = grid[row - 1][col];
            let left = grid[row][col - 1];
            if above.is_some() && left.is_some() {
                // Place the overlap that isn't already placed
                let above = above.unwrap();
                let left = left.unwrap();

                let above_set = adjacency_list.get(&above).unwrap();
                let left_set = adjacency_list.get(&left).unwrap();

                for could_place in above_set.intersection(&left_set) {
                    if !placed.contains(could_place) {
                        grid[row][col] = Some(*could_place);
                        placed.insert(*could_place);
                        // println!("placed {} at ({}, {})", could_place, row, col);
                        break;
                    }
                }
            }

            row -= 1;
            col += 1;
            if row == 0 {
                break;
            }
        }
        // Check final corners more

        // Final corners can only be the last unplaced

        {
            // println!("Final Corner to check: ({index}, 0) ({}, {})", index - 1, 0,);
            let above = grid[index - 1][0];
            if above.is_some() {
                let above = above.unwrap();
                let above_set = adjacency_list.get(&above).unwrap();
                for could_place in above_set {
                    if !placed.contains(could_place) {
                        grid[index][0] = Some(*could_place);
                        placed.insert(*could_place);
                        // println!("placed {} at ({}, {})", could_place, index, 0);
                        break;
                    }
                }
            }
        }

        {
            // println!("Final Corner to check: (0, {index}) ({}, {})", 0, index - 1);
            let left = grid[0][index - 1];
            if left.is_some() {
                let left = left.unwrap();
                let left_set = adjacency_list.get(&left).unwrap();
                for could_place in left_set {
                    if !placed.contains(could_place) {
                        grid[0][index] = Some(*could_place);
                        placed.insert(*could_place);
                        // println!("placed {} at ({}, {})", could_place, 0, index);
                        break;
                    }
                }
            }
        }

        // println!(
        //     "Index: {index} placed: {} adjacency_list: {}",
        //     placed.len(),
        //     adjacency_list.len()
        // );

        if placed.len() == adjacency_list.len() {
            break;
        }
    }

    let mut max_row_index = 0usize;
    while grid[max_row_index][0].is_some() {
        max_row_index += 1;
    }

    let mut max_col_index = 0usize;
    while grid[0][max_col_index].is_some() {
        max_col_index += 1;
    }

    println!("Grid: {}x{}", max_row_index, max_col_index);

    grid.truncate(max_row_index);
    for row_vec in grid.iter_mut() {
        row_vec.truncate(max_col_index);
    }

    let mut grid = grid
        .into_iter()
        .map(|row_vec| {
            row_vec
                .into_iter()
                .map(|elem| elem.unwrap())
                .collect::<Vec<u32>>()
        })
        .collect::<Vec<Vec<u32>>>();

    grid = grid.into_iter().rev().collect();
    grid = grid
        .into_iter()
        .map(|row_vec| row_vec.into_iter().rev().collect())
        .collect();
    // for row_index in 0..grid.len() {
    //     for col_index in 0..grid[0].len() {

    //     }
    // }

    for row_index in 0..grid.len() {
        for col_index in 0..grid[0].len() {
            if grid[row_index][col_index] == 1 {
                println!(
                    "{} is at ({}, {}), should be ({}, {}), diff ({}, {})",
                    grid[row_index][col_index],
                    row_index,
                    col_index,
                    47,
                    30,
                    47usize.abs_diff(row_index),
                    30usize.abs_diff(col_index),
                );
            }
            if grid[row_index][col_index] == 2 {
                println!(
                    "{} is at ({}, {}), should be ({}, {}), diff ({}, {})",
                    grid[row_index][col_index],
                    row_index,
                    col_index,
                    29,
                    59,
                    29usize.abs_diff(row_index),
                    59usize.abs_diff(col_index),
                );
            }
            if grid[row_index][col_index] == 3 {
                println!(
                    "{} is at ({}, {}), should be ({}, {}), diff ({}, {})",
                    grid[row_index][col_index],
                    row_index,
                    col_index,
                    56,
                    35,
                    56usize.abs_diff(row_index),
                    35usize.abs_diff(col_index),
                );
            }
            if grid[row_index][col_index] == 2026 {
                println!(
                    "{} is at ({}, {})",
                    grid[row_index][col_index], row_index, col_index
                );
            }
        }
    }

    Ok(())
}
