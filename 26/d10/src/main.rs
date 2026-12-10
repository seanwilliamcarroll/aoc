use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, VecDeque},
};

use common::{
    Grid,
    Tile,
    get_input_file,
    // grid_from_raw_lines,
    read_from_file,
};

const CRYSTAL: Tile = '#';
const ROBOT: Tile = '@';
const SHELTER: Tile = 'S';

type Coord = (usize, usize);

fn column_is_barrier(grid: &Grid, col_index: usize) -> bool {
    for row in grid {
        if row[col_index] != CRYSTAL {
            return false;
        }
    }
    true
}

fn copy_submaze(grid: &Grid, initial_column: usize, ending_column: usize) -> Grid {
    let out = grid
        .clone()
        .into_iter()
        .map(|row_vec| {
            row_vec
                .into_iter()
                .skip(initial_column)
                .take(ending_column - initial_column + 1)
                .collect::<Vec<Tile>>()
        })
        .collect::<Grid>();

    out
}

fn find_coords(grid: &Grid, tile: Tile) -> Coord {
    for row_index in 0..grid.len() {
        for col_index in 0..grid[0].len() {
            if grid[row_index][col_index] == tile {
                return (row_index, col_index);
            }
        }
    }
    panic!("Couldn't find it!");
}

fn find_next_paths(grid: &Grid, row_index: usize, col_index: usize, next_paths: &mut Vec<Coord>) {
    if row_index > 0 && grid[row_index - 1][col_index] != CRYSTAL {
        next_paths.push((row_index - 1, col_index));
    }
    if col_index > 0 && grid[row_index][col_index - 1] != CRYSTAL {
        next_paths.push((row_index, col_index - 1));
    }
    if row_index < grid.len() - 1 && grid[row_index + 1][col_index] != CRYSTAL {
        next_paths.push((row_index + 1, col_index));
    }
    if col_index < grid[0].len() - 1 && grid[row_index][col_index + 1] != CRYSTAL {
        next_paths.push((row_index, col_index + 1));
    }
}

#[derive(Clone, Copy)]
enum Direction {
    North,
    South,
    East,
    West,
}

fn next_coords_from_dir(grid: &Grid, row_index: usize, col_index: usize, dir: Direction) -> Coord {
    match dir {
        Direction::North => {
            if row_index > 0 && grid[row_index - 1][col_index] != CRYSTAL {
                return (row_index - 1, col_index);
            }
        }
        Direction::South => {
            if row_index < grid.len() - 1 && grid[row_index + 1][col_index] != CRYSTAL {
                return (row_index + 1, col_index);
            }
        }
        Direction::East => {
            if col_index < grid[0].len() - 1 && grid[row_index][col_index + 1] != CRYSTAL {
                return (row_index, col_index + 1);
            }
        }
        Direction::West => {
            if col_index > 0 && grid[row_index][col_index - 1] != CRYSTAL {
                return (row_index, col_index - 1);
            }
        }
    }
    (row_index, col_index)
}

fn find_shortest_broadcast_path(grids: &[Grid]) -> usize {
    // Find robot starting points and shelter ending points
    let mut robot_coords = vec![];
    for grid in grids {
        robot_coords.push(find_coords(grid, ROBOT));
    }
    let mut shelter_coords = vec![];
    for grid in grids {
        shelter_coords.push(find_coords(grid, SHELTER));
    }

    println!("Robots: {robot_coords:?}");
    println!("Shelters: {shelter_coords:?}");

    let mut shortest_distances = HashMap::new();

    shortest_distances.insert(robot_coords.clone(), 0usize);

    let mut next_to_check = BinaryHeap::new();
    next_to_check.push(Reverse((usize::MAX, 0usize, robot_coords.clone())));

    let mut next_spot_to_check = vec![];

    while let Some(Reverse((_, distance, coords))) = next_to_check.pop() {
        if coords == shelter_coords {
            let mut max_grid_distance_to_goal = 0usize;
            for grid_index in 0..grids.len() {
                let dist = shelter_coords[grid_index].0.abs_diff(coords[grid_index].0)
                    + shelter_coords[grid_index].1.abs_diff(coords[grid_index].1);
                max_grid_distance_to_goal = max_grid_distance_to_goal.max(dist);
            }
            println!("Found path of distance: {distance} ({max_grid_distance_to_goal})");
            return distance;
        }
        // Check 4 possible directions we could go
        // For each one, calculate distance we've traveled to get there as distance + 1,
        // and insert if new or less than what we've already found
        // Add to queue if less or new, distance calculated by heuristic

        for direction in [
            Direction::North,
            Direction::South,
            Direction::East,
            Direction::West,
        ] {
            let mut next_spot = vec![];
            for grid_index in 0..grids.len() {
                next_spot.push(next_coords_from_dir(
                    &grids[grid_index],
                    coords[grid_index].0,
                    coords[grid_index].1,
                    direction,
                ));
            }
            if next_spot == coords {
                continue;
            }
            next_spot_to_check.push(next_spot);
        }

        for spot in next_spot_to_check {
            let mut max_grid_distance_to_goal = 0usize;
            for grid_index in 0..grids.len() {
                let dist = shelter_coords[grid_index].0.abs_diff(spot[grid_index].0)
                    + shelter_coords[grid_index].1.abs_diff(spot[grid_index].1);
                max_grid_distance_to_goal = max_grid_distance_to_goal.max(dist);
            }

            if let Some(shortest_dist) = shortest_distances.get_mut(&spot) {
                if distance + 1 < *shortest_dist {
                    next_to_check.push(Reverse((
                        distance + 1 + max_grid_distance_to_goal,
                        distance + 1,
                        spot,
                    )));
                    *shortest_dist = distance + 1;
                } else {
                    // The same or farther, skip
                }
            } else {
                // Never been here before
                shortest_distances.insert(spot.clone(), distance + 1);
                next_to_check.push(Reverse((
                    distance + 1 + max_grid_distance_to_goal,
                    distance + 1,
                    spot,
                )));
            }
        }

        next_spot_to_check = vec![];
    }

    0usize
}

fn find_shortest_path(grid: &Grid) -> usize {
    // Find robot starting point and shelter ending point

    // Do BFS to find shortest path
    let robot_coords = find_coords(grid, ROBOT);
    let shelter_coords = find_coords(grid, SHELTER);

    let mut shortest_paths = vec![vec![usize::MAX; grid[0].len()]; grid.len()];
    shortest_paths[robot_coords.0][robot_coords.1] = 0;

    let mut next_to_check: VecDeque<Coord> = VecDeque::new();

    let mut possible_next_steps: Vec<Coord> = vec![];

    next_to_check.push_back(robot_coords);

    while !next_to_check.is_empty() {
        let next = next_to_check.pop_front().expect("Just checked is_empty");
        let (row_index, col_index) = next;

        find_next_paths(grid, row_index, col_index, &mut possible_next_steps);
        for next_step in &possible_next_steps {
            let (next_row_index, next_col_index) = *next_step;
            if shortest_paths[next_row_index][next_col_index]
                > shortest_paths[row_index][col_index] + 1
            {
                // New shortest path found
                shortest_paths[next_row_index][next_col_index] =
                    shortest_paths[row_index][col_index] + 1;
                next_to_check.push_back(*next_step);
            }
        }
        possible_next_steps.clear();
    }

    shortest_paths[shelter_coords.0][shelter_coords.1]
}

fn main() -> std::io::Result<()> {
    let filepath = get_input_file()?;
    let raw_lines = read_from_file(&filepath)?;

    println!("Found {} lines", raw_lines.len());

    let mut regions: Vec<Grid> = vec![];

    let mut current_region: Grid = vec![];
    for line in raw_lines {
        if line.is_empty() {
            regions.push(current_region);
            current_region = vec![];
            continue;
        }
        current_region.push(line.chars().collect::<Vec<Tile>>());
    }
    regions.push(current_region);

    println!("Found {} regions", regions.len());

    let mut final_score = 1usize;
    let mut final_score_part2 = 1usize;

    for region in regions {
        // Look for parallel grids

        let mut submazes = vec![];

        let mut initial_column = 0usize;
        let mut ending_column = initial_column + 1;
        while ending_column < region[0].len() - 1 {
            while !column_is_barrier(&region, ending_column) {
                ending_column += 1;
            }
            submazes.push(copy_submaze(&region, initial_column, ending_column));
            println!("Submaze: [{initial_column}, {ending_column}]");
            initial_column = ending_column;
            ending_column = initial_column + 1;
        }

        let mut sum = 0usize;
        for submaze in &submazes {
            for row in submaze {
                for tile in row {
                    print!("{tile}");
                }
                println!();
            }
            let shortest_dist = find_shortest_path(submaze);
            println!("Shortest dist: {shortest_dist}");
            println!();
            sum += shortest_dist;
        }
        println!("Sum: {sum}");

        println!();
        final_score *= sum;

        // Do broadcast work
        let part2_distance = find_shortest_broadcast_path(&submazes);
        final_score_part2 *= part2_distance;
    }

    println!("Score: {final_score}");
    println!("Score: {final_score_part2}");

    Ok(())
}
