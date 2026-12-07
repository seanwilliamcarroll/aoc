use std::collections::HashMap;

use common::{get_input_file, read_from_file};

#[derive(Clone)]
enum Location {
    Absolute(i32, i32),
    Offset(i32, i32, String),
    Between(String, String),
}

impl Location {
    fn from_line(line: &str) -> (String, Self) {
        let words = line.split_whitespace().collect::<Vec<_>>();
        let identifier = words[0];
        let location = match (words[1], words[2]) {
            ("is", "at") => {
                // Absolute
                let pair = words[3].split(',').collect::<Vec<_>>();
                Self::Absolute(
                    pair[0].parse::<i32>().expect("Bad parsing"),
                    pair[1].parse::<i32>().expect("Bad parsing"),
                )
            }
            ("is", "between") => Self::Between(words[3].to_owned(), words[5].to_owned()),
            ("is", coordinate_offset) => {
                let pair = coordinate_offset.split(',').collect::<Vec<_>>();
                Self::Offset(
                    pair[0].parse::<i32>().expect("Bad parsing"),
                    pair[1].parse::<i32>().expect("Bad parsing"),
                    words[4].to_owned(),
                )
            }
            _ => panic!("Bad parse!"),
        };
        (identifier.to_owned(), location)
    }
}

fn main() -> std::io::Result<()> {
    let filepath = get_input_file()?;
    let raw_lines = read_from_file(&filepath)?;

    println!("Found {} lines", raw_lines.len());

    let mut absolutes: HashMap<String, Location> = HashMap::new();
    let mut indirects: HashMap<String, Location> = HashMap::new();

    for line in &raw_lines {
        let (identifier, location) = Location::from_line(line);
        match &location {
            Location::Absolute(_, _) => {
                absolutes.insert(identifier, location);
            }
            Location::Offset(_, _, _) | Location::Between(_, _) => {
                indirects.insert(identifier, location);
            }
        }
    }

    loop {
        let mut can_solve = vec![];

        for (identifier, location) in &indirects {
            match location {
                Location::Offset(x_offset, y_offset, original) => {
                    if let Some(Location::Absolute(x, y)) = absolutes.get(original) {
                        can_solve.push(identifier.to_owned());
                        absolutes.insert(
                            identifier.to_owned(),
                            Location::Absolute(x + *x_offset, y + *y_offset),
                        );
                    }
                }
                Location::Between(left, right) => {
                    if let (
                        Some(Location::Absolute(left_x, left_y)),
                        Some(Location::Absolute(right_x, right_y)),
                    ) = (absolutes.get(left), absolutes.get(right))
                    {
                        can_solve.push(identifier.to_owned());
                        absolutes.insert(
                            identifier.to_owned(),
                            Location::Absolute((*left_x + *right_x) / 2, (*left_y + *right_y) / 2),
                        );
                    }
                }
                _ => panic!("Bad entry"),
            }
        }

        if let Some(Location::Absolute(shovel_x, shovel_y)) = absolutes.get("SHOVEL") {
            println!("Shovel at {shovel_x},{shovel_y}");
            break;
        }

        for entry in can_solve {
            indirects.remove(&entry);
        }
    }

    Ok(())
}
