use std::collections::HashMap;

use common::{get_input_file, read_from_file};
use z3::{SatResult, Solver, ast::Real};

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

    part2(&raw_lines);

    Ok(())
}

/// Part 2: X sits in a web of cyclic / redundant definitions that forward
/// propagation can't untangle, so hand *every* line to z3 as an equation.
fn part2(raw_lines: &[String]) {
    let solver = Solver::new();
    // One pair of z3 unknowns per location name. Real, not Int: some unrelated
    // midpoints land on .5, which would make an Int system unsat.
    let mut vars: HashMap<String, (Real, Real)> = HashMap::new();
    let mut var = |name: &str| {
        vars.entry(name.to_owned())
            .or_insert_with(|| {
                (
                    Real::new_const(format!("{name}_x")),
                    Real::new_const(format!("{name}_y")),
                )
            })
            .clone()
    };

    for line in raw_lines {
        let (identifier, location) = Location::from_line(line);
        let (x, y) = var(&identifier);
        let num = |n: i32| Real::from_rational(n as i64, 1);
        match location {
            Location::Absolute(ax, ay) => {
                solver.assert(x.eq(num(ax)));
                solver.assert(y.eq(num(ay)));
            }
            Location::Offset(dx, dy, original) => {
                let (ox, oy) = var(&original);
                solver.assert(x.eq(&ox + num(dx)));
                solver.assert(y.eq(&oy + num(dy)));
            }
            Location::Between(left, right) => {
                // 2*mid == left + right avoids division entirely.
                let (lx, ly) = var(&left);
                let (rx, ry) = var(&right);
                solver.assert((&x * num(2)).eq(&lx + &rx));
                solver.assert((&y * num(2)).eq(&ly + &ry));
            }
        }
    }

    match solver.check() {
        SatResult::Sat => {
            let model = solver.get_model().expect("sat but no model");
            let Some((x, y)) = vars.get("X") else {
                println!("No X in this input");
                return;
            };
            // Values come back as exact rationals (numerator, denominator).
            let show = |v: &Real| match model.eval(v, true).and_then(|v| v.as_rational()) {
                Some((n, 1)) => n.to_string(),
                Some((n, d)) => format!("{n}/{d}"),
                None => "?".to_owned(),
            };
            println!("X at {},{}", show(x), show(y));
        }
        other => println!("Solver says: {other:?}"),
    }
}
