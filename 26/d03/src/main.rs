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

    Ok(())
}
