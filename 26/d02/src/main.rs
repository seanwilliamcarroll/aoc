use common::{get_input_file, read_from_file};

fn map_to_number(character: char) -> usize {
    match character {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Not possible"),
    }
}

fn main() -> std::io::Result<()> {
    let filepath = get_input_file()?;
    let raw_lines = read_from_file(&filepath)?;

    println!("Found {} lines", raw_lines.len());

    let mut position = 0usize;
    let mut distance = 0usize;

    for character in raw_lines[0].chars() {
        let next_pos = map_to_number(character);

        let new_distance = if next_pos == position {
            6
        } else {
            ((6 + next_pos) - position) % 6
        };

        distance += new_distance;
        position = next_pos;
    }

    println!("distance: {distance}");

    Ok(())
}
