use common::{Grid, Tile, get_input_file, grid_from_raw_lines, read_from_file};

const OBSTRUCTION: Tile = '#';
const DAMAGED: Tile = '.';
const VERTICAL: Tile = '|';
const HORIZONAL: Tile = '-';

const BELOW_RIGHT: Tile = 'F';
const BELOW_LEFT: Tile = '7';
const ABOVE_RIGHT: Tile = 'L';
const ABOVE_LEFT: Tile = 'J';

fn can_connect_above(grid: &Grid, row_index: usize, col_index: usize) -> bool {
    if row_index == 0 {
        false
    } else {
        let tile = grid[row_index - 1][col_index];
        matches!(tile, DAMAGED | VERTICAL | BELOW_LEFT | BELOW_RIGHT)
    }
}

fn can_connect_below(grid: &Grid, row_index: usize, col_index: usize) -> bool {
    let num_rows = grid.len();
    if row_index >= num_rows - 1 {
        false
    } else {
        let tile = grid[row_index + 1][col_index];
        matches!(tile, DAMAGED | VERTICAL | ABOVE_LEFT | ABOVE_RIGHT)
    }
}

fn can_connect_left(grid: &Grid, row_index: usize, col_index: usize) -> bool {
    if col_index == 0 {
        false
    } else {
        let tile = grid[row_index][col_index - 1];
        matches!(tile, DAMAGED | HORIZONAL | ABOVE_RIGHT | BELOW_RIGHT)
    }
}

fn can_connect_right(grid: &Grid, row_index: usize, col_index: usize) -> bool {
    let num_cols = grid[0].len();
    if col_index >= num_cols - 1 {
        false
    } else {
        let tile = grid[row_index][col_index + 1];
        matches!(tile, DAMAGED | HORIZONAL | ABOVE_LEFT | BELOW_LEFT)
    }
}

fn is_trace(tile: Tile) -> bool {
    matches!(
        tile,
        VERTICAL | HORIZONAL | BELOW_LEFT | BELOW_RIGHT | ABOVE_LEFT | ABOVE_RIGHT
    )
}

fn tile_print_time(tile: Tile) -> usize {
    match tile {
        VERTICAL => 2,
        HORIZONAL => 3,
        BELOW_RIGHT => 5,
        BELOW_LEFT => 7,
        ABOVE_RIGHT => 11,
        ABOVE_LEFT => 13,
        _ => 0,
    }
}

fn score_grid(grid: &Grid) -> usize {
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

                let above = can_connect_above(&grid, row_index, col_index);
                let below = can_connect_below(&grid, row_index, col_index);
                let right = can_connect_right(&grid, row_index, col_index);
                let left = can_connect_left(&grid, row_index, col_index);

                if above && below && !right && !left {
                    to_add.push((row_index, col_index, VERTICAL));
                } else if !above && !below && right && left {
                    to_add.push((row_index, col_index, HORIZONAL));
                } else if above && !below && right && !left {
                    to_add.push((row_index, col_index, ABOVE_RIGHT));
                } else if above && !below && !right && left {
                    to_add.push((row_index, col_index, ABOVE_LEFT));
                } else if !above && below && !right && left {
                    to_add.push((row_index, col_index, BELOW_LEFT));
                } else if !above && below && right && !left {
                    to_add.push((row_index, col_index, BELOW_RIGHT));
                }

                // Check if traces as well

                let above = above && is_trace(grid[row_index - 1][col_index]);
                let below = below && is_trace(grid[row_index + 1][col_index]);
                let right = right && is_trace(grid[row_index][col_index + 1]);
                let left = left && is_trace(grid[row_index][col_index - 1]);

                if above && below && !right && !left {
                    to_add.push((row_index, col_index, VERTICAL));
                } else if !above && !below && right && left {
                    to_add.push((row_index, col_index, HORIZONAL));
                } else if above && !below && right && !left {
                    to_add.push((row_index, col_index, ABOVE_RIGHT));
                } else if above && !below && !right && left {
                    to_add.push((row_index, col_index, ABOVE_LEFT));
                } else if !above && below && !right && left {
                    to_add.push((row_index, col_index, BELOW_LEFT));
                } else if !above && below && right && !left {
                    to_add.push((row_index, col_index, BELOW_RIGHT));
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

    // println!("--------------------------------------------------------------------------------");

    // for row_index in 0..num_rows {
    //     for col_index in 0..num_cols {
    //         print!("{}", grid[row_index][col_index]);
    //     }
    //     println!();
    // }

    println!("Print time: {}", score_grid(&grid));

    Ok(())
}
