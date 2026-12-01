use common::{
    // RawLines,
    get_input_file,
    read_from_file,
};
use std::collections::HashMap;

fn main() -> std::io::Result<()> {
    let filepath = get_input_file()?;
    let raw_lines = read_from_file(&filepath)?;

    println!("Found {} lines", raw_lines.len());

    let mut counter: HashMap<u32, usize> = HashMap::new();

    for line in &raw_lines {
        let number = line.parse::<u32>().expect("");
        let entry = counter.entry(number).or_insert(0);
        *entry += 1;
        // println!("{number}");
    }

    let mut sorted = counter.into_iter().collect::<Vec<_>>();
    sorted.sort_by(|a, b| b.1.cmp(&a.1));

    let product: u32 = sorted.iter().take(3).map(|(k, _)| k).product();

    println!("Product: {product}");

    let product: u32 = sorted.iter().rev().take(3).map(|(k, _)| k).product();

    println!("Product: {product}");

    Ok(())
}
