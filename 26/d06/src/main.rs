use std::collections::{HashMap, HashSet};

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

fn remove_outer_ring(adjacency_list: &mut HashMap<u32, HashSet<u32>>) {
    let mut outer_ring: Vec<u32> = vec![];

    for (node, adjacent_nodes) in adjacency_list.iter() {
        if adjacent_nodes.len() < 4 {
            outer_ring.push(*node);
        }
    }

    for node in &outer_ring {
        let other_links = adjacency_list
            .remove(node)
            .expect("Already found to have this");
        for link in other_links {
            adjacency_list
                .get_mut(&link)
                .expect("Must have the other side of this link")
                .remove(node);
        }
    }
}

fn main() -> std::io::Result<()> {
    let filepath = get_input_file()?;
    let raw_lines = read_from_file(&filepath)?;

    println!("Found {} lines", raw_lines.len());

    // So many hashsets is not efficient for 4 numbers max, but fine for now
    let mut adjacency_list: HashMap<u32, HashSet<u32>> = HashMap::new();

    for line in &raw_lines {
        let line = line.as_bytes();
        let (node, dash_position) = next_number(line, 0);
        assert_eq!(line[dash_position], b'-');
        let mut position = dash_position + 1;

        while position < line.len() {
            let (adjacent_node, new_position) = next_number(line, position);
            position = new_position + 1;
            adjacency_list
                .entry(node)
                .or_insert(HashSet::new())
                .insert(adjacent_node);
            adjacency_list
                .entry(adjacent_node)
                .or_insert(HashSet::new())
                .insert(node);
        }
    }

    while adjacency_list.len() > 1 {
        remove_outer_ring(&mut adjacency_list);
    }

    let mut final_nodes = adjacency_list.into_iter().collect::<Vec<_>>();

    let (final_node, links) = final_nodes.pop().expect("Already checked");

    assert!(links.is_empty());
    println!("Central node: {final_node}");

    Ok(())
}
