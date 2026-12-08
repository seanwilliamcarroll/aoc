use common::{get_input_file, read_from_file};

fn get_step(input: usize) -> usize {
    (((8 * input) + 1).isqrt() + 1) / 2
}

fn get_previous_index(index: usize, seed_length: usize) -> usize {
    let n = get_step(index - seed_length);
    let k = index - seed_length - n * (n - 1) / 2;
    2 * n - 2 - k
}

fn main() -> std::io::Result<()> {
    let filepath = get_input_file()?;
    let raw_lines = read_from_file(&filepath)?;

    println!("Found {} lines", raw_lines.len());

    let original_seed = raw_lines[0]
        .split_whitespace()
        .last()
        .expect("Must be a seed");
    let start = raw_lines[1]
        .split_whitespace()
        .last()
        .expect("Must be a seed")
        .parse::<usize>()
        .expect("Must be a number");
    let length = raw_lines[2]
        .split_whitespace()
        .last()
        .expect("Must be a seed")
        .parse::<usize>()
        .expect("Must be a number");
    let inital_seed_len = original_seed.len();
    println!("Seed: {original_seed} starts at {start} with length {length}");

    let mut seed = original_seed.to_owned().into_bytes();

    // Brute force to start
    let mut step = 1usize;
    while seed.len() < start + length {
        for index in (0..step).rev() {
            seed.push(seed[(step - 1) + index]);
        }

        step += 1;
    }

    let password = std::str::from_utf8(&seed[(start - 1)..(start - 1) + length])
        .expect("Shouldn't fail, all ascii");

    println!("Password: {password}");

    let additional_start_offset = 100_000_000_000_000usize;

    let index = additional_start_offset + start - 1;

    print!("Password: ");

    for offset in 0..length {
        let index = index + offset;
        let mut previous_index = get_previous_index(index, inital_seed_len);

        while previous_index >= inital_seed_len {
            previous_index = get_previous_index(previous_index, inital_seed_len);
        }

        print!("{}", original_seed.chars().nth(previous_index).unwrap());
    }
    println!();
    Ok(())
}
