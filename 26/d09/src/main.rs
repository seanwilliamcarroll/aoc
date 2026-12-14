use common::{Grid, Tile, get_input_file, grid_from_raw_lines, read_from_file};

const OBSTRUCTION: Tile = '#';
const DAMAGED: Tile = '.';
const VERTICAL: Tile = '|';
const HORIZONAL: Tile = '-';

const SOUTH_EAST: Tile = 'F';
const SOUTH_WEST: Tile = '7';
const NORTH_EAST: Tile = 'L';
const NORTH_WEST: Tile = 'J';

// Need to check if a tile can be placed at a spot, based on what surrounds it

fn can_place_here(grid: &Grid, tile: Tile, row_index: usize, col_index: usize) -> bool {
    let try_north = row_index > 0;
    let try_south = row_index < grid.len() - 1;
    let try_east = col_index < grid[0].len() - 1;
    let try_west = col_index > 0;

    let expects_north_connection = try_north
        && matches!(
            grid[row_index - 1][col_index],
            DAMAGED | VERTICAL | SOUTH_WEST | SOUTH_EAST
        );

    let expects_no_north_connection = !try_north
        || matches!(
            grid[row_index - 1][col_index],
            DAMAGED | OBSTRUCTION | HORIZONAL | NORTH_WEST | NORTH_EAST
        );

    let expects_south_connection = try_south
        && matches!(
            grid[row_index + 1][col_index],
            DAMAGED | VERTICAL | NORTH_WEST | NORTH_EAST
        );

    let expects_no_south_connection = !try_south
        || matches!(
            grid[row_index + 1][col_index],
            DAMAGED | OBSTRUCTION | HORIZONAL | SOUTH_WEST | SOUTH_EAST
        );

    let expects_east_connection = try_east
        && matches!(
            grid[row_index][col_index + 1],
            DAMAGED | HORIZONAL | NORTH_WEST | SOUTH_WEST
        );

    let expects_no_east_connection = !try_east
        || matches!(
            grid[row_index][col_index + 1],
            DAMAGED | OBSTRUCTION | VERTICAL | NORTH_EAST | SOUTH_EAST
        );

    let expects_west_connection = try_west
        && matches!(
            grid[row_index][col_index - 1],
            DAMAGED | HORIZONAL | NORTH_EAST | SOUTH_EAST
        );

    let expects_no_west_connection = !try_west
        || matches!(
            grid[row_index][col_index - 1],
            DAMAGED | OBSTRUCTION | VERTICAL | NORTH_WEST | SOUTH_WEST
        );

    match tile {
        VERTICAL => {
            expects_north_connection
                && expects_no_east_connection
                && expects_south_connection
                && expects_no_west_connection
        }
        HORIZONAL => {
            expects_no_north_connection
                && expects_east_connection
                && expects_no_south_connection
                && expects_west_connection
        }
        NORTH_EAST => {
            expects_north_connection
                && expects_east_connection
                && expects_no_south_connection
                && expects_no_west_connection
        }
        NORTH_WEST => {
            expects_north_connection
                && expects_no_east_connection
                && expects_no_south_connection
                && expects_west_connection
        }
        SOUTH_EAST => {
            expects_no_north_connection
                && expects_east_connection
                && expects_south_connection
                && expects_no_west_connection
        }
        SOUTH_WEST => {
            expects_no_north_connection
                && expects_no_east_connection
                && expects_south_connection
                && expects_west_connection
        }
        _ => todo!(),
    }
}

fn can_connect_north(grid: &Grid, row_index: usize, col_index: usize) -> bool {
    if row_index == 0 {
        false
    } else {
        let tile = grid[row_index - 1][col_index];
        matches!(tile, DAMAGED | VERTICAL | SOUTH_WEST | SOUTH_EAST)
    }
}

fn can_connect_south(grid: &Grid, row_index: usize, col_index: usize) -> bool {
    let num_rows = grid.len();
    if row_index >= num_rows - 1 {
        false
    } else {
        let tile = grid[row_index + 1][col_index];
        matches!(tile, DAMAGED | VERTICAL | NORTH_WEST | NORTH_EAST)
    }
}

fn can_connect_west(grid: &Grid, row_index: usize, col_index: usize) -> bool {
    if col_index == 0 {
        false
    } else {
        let tile = grid[row_index][col_index - 1];
        matches!(tile, DAMAGED | HORIZONAL | NORTH_EAST | SOUTH_EAST)
    }
}

fn can_connect_east(grid: &Grid, row_index: usize, col_index: usize) -> bool {
    let num_cols = grid[0].len();
    if col_index >= num_cols - 1 {
        false
    } else {
        let tile = grid[row_index][col_index + 1];
        matches!(tile, DAMAGED | HORIZONAL | NORTH_WEST | SOUTH_WEST)
    }
}

fn is_trace(tile: Tile) -> bool {
    matches!(
        tile,
        VERTICAL | HORIZONAL | SOUTH_WEST | SOUTH_EAST | NORTH_WEST | NORTH_EAST
    )
}

fn score_grid(grid: &Grid) -> usize {
    fn tile_print_time(tile: Tile) -> usize {
        match tile {
            VERTICAL => 2,
            HORIZONAL => 3,
            SOUTH_EAST => 5,
            SOUTH_WEST => 7,
            NORTH_EAST => 11,
            NORTH_WEST => 13,
            _ => 0,
        }
    }
    let num_rows = grid.len();
    let num_cols = grid[0].len();

    let mut score = 0usize;

    for row_index in 0..num_rows {
        for col_index in 0..num_cols {
            let tile = grid[row_index][col_index];
            let base_print_time = tile_print_time(tile);
            let position_factor = 1 + row_index + (1000 * col_index);
            score += base_print_time * position_factor;
        }
    }

    score
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
enum Direction {
    North,
    South,
    East,
    West,
}

impl Direction {
    fn opposite(self) -> Self {
        match self {
            Self::North => Self::South,
            Self::South => Self::North,
            Self::East => Self::West,
            Self::West => Self::East,
        }
    }
}

fn get_possible_directions(tile: Tile) -> (Direction, Direction) {
    match tile {
        VERTICAL => (Direction::North, Direction::South),
        HORIZONAL => (Direction::East, Direction::West),
        NORTH_EAST => (Direction::North, Direction::East),
        NORTH_WEST => (Direction::North, Direction::West),
        SOUTH_EAST => (Direction::South, Direction::East),
        SOUTH_WEST => (Direction::South, Direction::West),
        _ => todo!(),
    }
}

fn grid_complete(grid: &Grid) -> bool {
    // Need to go through entire grid and make sure once connected line
    let (mut row_index, mut col_index) = (0usize, 0usize);

    let possible_directions = get_possible_directions(grid[row_index][col_index]);

    let mut next_dir = possible_directions.0;
    let mut steps = 0usize;

    // println!("Possible dirs: {possible_directions:?}");

    // while row_index != 0 && col_index != 0 && next_dir != possible_directions.1 {
    loop {
        match next_dir {
            Direction::North => {
                row_index -= 1;
            }
            Direction::South => {
                row_index += 1;
            }
            Direction::East => {
                col_index += 1;
            }
            Direction::West => {
                col_index -= 1;
            }
        }

        let new_possible_directions = get_possible_directions(grid[row_index][col_index]);

        next_dir = if new_possible_directions.0 == next_dir.opposite() {
            new_possible_directions.1
        } else {
            new_possible_directions.0
        };

        steps += 1;
        if row_index == 0 && col_index == 0 {
            break;
        }
    }

    let number_obstructions = grid
        .iter()
        .map(|row_vec| {
            row_vec
                .iter()
                .map(|tile| if *tile == OBSTRUCTION { 1 } else { 0 })
                .sum::<usize>()
        })
        .sum::<usize>();

    // println!("Num obstructions: {number_obstructions}, steps: {steps}");

    steps == (grid.len() * grid[0].len() - number_obstructions)
}

fn closed_small_loop(grid: &Grid, row_index: usize, col_index: usize) -> bool {
    // Need to go through entire grid and make sure once connected line
    let (orig_row_index, orig_col_index) = (row_index, col_index);
    let (mut row_index, mut col_index) = (row_index, col_index);

    let possible_directions = get_possible_directions(grid[row_index][col_index]);

    let mut next_dir = possible_directions.0;

    let number_obstructions = grid
        .iter()
        .map(|row_vec| {
            row_vec
                .iter()
                .map(|tile| if *tile == OBSTRUCTION { 1 } else { 0 })
                .sum::<usize>()
        })
        .sum::<usize>();
    let mut steps = 0usize;

    // println!("Possible dirs: {possible_directions:?}");

    // while row_index != 0 && col_index != 0 && next_dir != possible_directions.1 {
    loop {
        match next_dir {
            Direction::North => {
                row_index -= 1;
            }
            Direction::South => {
                row_index += 1;
            }
            Direction::East => {
                col_index += 1;
            }
            Direction::West => {
                col_index -= 1;
            }
        }

        if grid[row_index][col_index] == DAMAGED {
            return false;
        }

        let new_possible_directions = get_possible_directions(grid[row_index][col_index]);

        next_dir = if new_possible_directions.0 == next_dir.opposite() {
            new_possible_directions.1
        } else {
            new_possible_directions.0
        };

        steps += 1;
        if row_index == orig_row_index && col_index == orig_col_index {
            return steps < (grid.len() * grid[0].len() - number_obstructions);
        }
    }
}

fn try_place_next_tile(grid: &mut Grid, row_index: usize, col_index: usize) {
    // Recursive function, look for next DAMAGED trace to replace
    let mut row_index = row_index;
    let mut col_index = col_index;

    while row_index < grid.len()
        && col_index < grid[0].len()
        && grid[row_index][col_index] != DAMAGED
    {
        row_index += 1;
        if row_index == grid.len() {
            row_index = 0;
            col_index += 1;
        }
    }

    if col_index == grid[0].len() {
        // No more DAMAGED traces, check completion
        if grid_complete(grid) {
            println!("Completed with print time: {}", score_grid(grid));
        }
        return;
    }

    // println!("Damaged tile at: {row_index},{col_index}");

    // Otherwise we've found a DAMAGED tile
    assert_eq!(grid[row_index][col_index], DAMAGED);

    for new_tile in [
        VERTICAL, HORIZONAL, NORTH_EAST, NORTH_WEST, SOUTH_EAST, SOUTH_WEST,
    ] {
        if can_place_here(grid, new_tile, row_index, col_index) {
            grid[row_index][col_index] = new_tile;
            if !closed_small_loop(grid, row_index, col_index) {
                try_place_next_tile(grid, row_index, col_index);
            }
            // println!("Recurse");
            grid[row_index][col_index] = DAMAGED;
            // } else {
            //     println!("Can't place {new_tile} at {row_index},{col_index}");
        }
    }
}

fn main() -> std::io::Result<()> {
    let filepath = get_input_file()?;
    let raw_lines = read_from_file(&filepath)?;

    println!("Found {} lines", raw_lines.len());

    let mut grid = grid_from_raw_lines(raw_lines);

    let num_rows = grid.len();
    let num_cols = grid[0].len();

    // for row_index in 0..num_rows {
    //     for col_index in 0..num_cols {
    //         print!("{}", grid[row_index][col_index]);
    //     }
    //     println!();
    // }

    let mut to_add = vec![];

    loop {
        // println!("Do check");
        for row_index in 0..num_rows {
            for col_index in 0..num_cols {
                if grid[row_index][col_index] != DAMAGED {
                    continue;
                }

                // for tile in [
                //     VERTICAL, HORIZONAL, NORTH_EAST, NORTH_WEST, SOUTH_EAST, SOUTH_WEST,
                // ] {
                //     if can_place_here(&grid, tile, row_index, col_index) {
                //         to_add.push((row_index, col_index, tile));
                //     }
                // }

                let north = can_connect_north(&grid, row_index, col_index);
                let south = can_connect_south(&grid, row_index, col_index);
                let east = can_connect_east(&grid, row_index, col_index);
                let west = can_connect_west(&grid, row_index, col_index);

                if north && south && !east && !west {
                    to_add.push((row_index, col_index, VERTICAL));
                } else if !north && !south && east && west {
                    to_add.push((row_index, col_index, HORIZONAL));
                } else if north && !south && east && !west {
                    to_add.push((row_index, col_index, NORTH_EAST));
                } else if north && !south && !east && west {
                    to_add.push((row_index, col_index, NORTH_WEST));
                } else if !north && south && !east && west {
                    to_add.push((row_index, col_index, SOUTH_WEST));
                } else if !north && south && east && !west {
                    to_add.push((row_index, col_index, SOUTH_EAST));
                }

                // Check if traces as well

                let north = north && is_trace(grid[row_index - 1][col_index]);
                let south = south && is_trace(grid[row_index + 1][col_index]);
                let east = east && is_trace(grid[row_index][col_index + 1]);
                let west = west && is_trace(grid[row_index][col_index - 1]);

                if north && south && !east && !west {
                    to_add.push((row_index, col_index, VERTICAL));
                } else if !north && !south && east && west {
                    to_add.push((row_index, col_index, HORIZONAL));
                } else if north && !south && east && !west {
                    to_add.push((row_index, col_index, NORTH_EAST));
                } else if north && !south && !east && west {
                    to_add.push((row_index, col_index, NORTH_WEST));
                } else if !north && south && !east && west {
                    to_add.push((row_index, col_index, SOUTH_WEST));
                } else if !north && south && east && !west {
                    to_add.push((row_index, col_index, SOUTH_EAST));
                }
            }
        }

        if to_add.is_empty() {
            break;
        }

        // println!("Do adds");
        for (row_index, col_index, new_tile) in &to_add {
            grid[*row_index][*col_index] = *new_tile;
            // println!("Add ({row_index},{col_index}): {new_tile}");
        }
        to_add.clear();
    }

    // for row_index in 0..num_rows {
    //     for col_index in 0..num_cols {
    //         print!("{}", grid[row_index][col_index]);
    //     }
    //     println!();
    // }

    println!("Print time: {}", score_grid(&grid));

    try_place_next_tile(&mut grid, 0, 0);

    Ok(())
}
