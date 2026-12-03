use common::{get_input_file, grid_from_raw_lines, read_from_file};

fn main() -> std::io::Result<()> {
    let filepath = get_input_file()?;
    let raw_lines = read_from_file(&filepath)?;

    println!("Found {} lines", raw_lines.len());

    let grid = grid_from_raw_lines(raw_lines);

    let mut squares_found = 0usize;

    for row_index in 0..grid.len() {
        for col_index in 0..grid[row_index].len() {
            // Begin search for next upper left corner
            if grid[row_index][col_index] != '#' {
                continue;
            }

            // Found corner
            let mut current_square_width = 1usize;

            while row_index + current_square_width < grid.len()
                && col_index + current_square_width < grid[row_index].len()
            {
                if grid[row_index + current_square_width][col_index] == '#'
                    && grid[row_index][col_index + current_square_width] == '#'
                    && grid[row_index + current_square_width][col_index + current_square_width]
                        == '#'
                {
                    squares_found += 1;
                }

                current_square_width += 1;
            }
        }
    }

    println!("Num Squares: {squares_found}");

    squares_found = 0usize;

    let num_rows = grid.len();
    let num_cols = grid[0].len();

    for row_index in 0..num_rows {
        for col_index in 0..num_cols {
            // Begin search for next upper left corner
            if grid[row_index][col_index] != '#' {
                continue;
            }

            // Found corner
            let mut row_offset = 0usize;
            let mut col_offset = 1usize;

            while row_index + row_offset < num_rows && col_index + col_offset < num_cols {
                if row_index + col_offset >= num_rows
                    || col_index < row_offset
                    || row_index + row_offset + col_offset >= num_rows
                    || col_index + col_offset < row_offset
                {
                    col_offset += 1;
                    if col_index + col_offset >= num_cols {
                        // Reset and go to next row
                        col_offset = 1;
                        row_offset += 1;
                        continue;
                    }
                    continue;
                }

                let (upper_right_row, upper_right_col) =
                    (row_index + row_offset, col_index + col_offset);
                let (lower_left_row, lower_left_col) =
                    (row_index + col_offset, col_index - row_offset);
                let (lower_right_row, lower_right_col) = (
                    row_index + row_offset + col_offset,
                    col_index + col_offset - row_offset,
                );

                if grid[upper_right_row][upper_right_col] == '#'
                    && grid[lower_left_row][lower_left_col] == '#'
                    && grid[lower_right_row][lower_right_col] == '#'
                {
                    squares_found += 1;
                }

                col_offset += 1;
                if col_index + col_offset >= num_cols {
                    // Reset and go to next row
                    col_offset = 1;
                    row_offset += 1;
                    continue;
                }
            }
        }
    }

    println!("Num Squares: {squares_found}");

    Ok(())
}
