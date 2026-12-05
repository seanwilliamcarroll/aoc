use std::collections::HashSet;

use common::{get_input_file, read_from_file};

enum Button {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Swap(u32, u32),
    Oct,
    Backspace,
}

fn convert_to_oct(input: u32) -> u32 {
    let mut output = 0u32;
    let mut current = input;
    let mut multiplier = 1u32;
    while current > 0 {
        let remainder = current % 8;
        current = current / 8;
        output += remainder * multiplier;
        multiplier *= 10;
    }
    output
}

fn swap(input: u32, from: u32, to: u32) -> u32 {
    let mut output = 0u32;
    let mut current = input;
    let mut multiplier = 1u32;

    if input == 0 && from == 0 {
        return to;
    }

    while current > 0 {
        let remainder = current % 10;
        let remainder = if remainder == from { to } else { remainder };
        current = current / 10;
        output += remainder * multiplier;
        multiplier *= 10;
    }

    output
}

impl Button {
    fn from_str(line: &str) -> Self {
        let bytes = line.as_bytes();
        assert_eq!(bytes[0], b'[');
        assert_eq!(bytes[bytes.len() - 1], b']');

        match bytes[1] {
            b'o' => Self::Oct,
            b'b' => Self::Backspace,
            b'/' => Self::Divide((bytes[2] - b'0') as u32),
            b'*' => Self::Multiply((bytes[2] - b'0') as u32),
            b'0'..=b'9' => {
                let initial_digit = (bytes[1] - b'0') as u32;
                if bytes[2] == b']' {
                    Self::Append(initial_digit)
                } else if bytes[2] == b'-' && bytes[3] == b'>' {
                    Self::Swap(initial_digit, (bytes[4] - b'0') as u32)
                } else {
                    panic!("Unexpected input: {line}")
                }
            }
            _ => panic!("Unexpected input: {line}"),
        }
    }

    fn apply(&self, input: u32) -> u32 {
        match self {
            Self::Append(digit) => input * 10 + digit,
            Self::Multiply(digit) => input * digit,
            Self::Divide(digit) => input / digit,
            Self::Swap(from, to) => swap(input, *from, *to),
            Self::Oct => convert_to_oct(input),
            Self::Backspace => input / 10,
        }
    }
}

// struct AttemptRecord {
//     number: u32,
//     buttons_tried: u16,
// }

// fn try_button(&mut self, index: usize) {
//     self.buttons_tried |= 1 << index;
// }

fn main() -> std::io::Result<()> {
    let filepath = get_input_file()?;
    let raw_lines = read_from_file(&filepath)?;

    println!("Found {} lines", raw_lines.len());

    let line = &raw_lines[0];
    let words = line.split_whitespace().collect::<Vec<&str>>();

    let buttons = words.into_iter().map(Button::from_str).collect::<Vec<_>>();

    // Brute force it to start
    let mut unique_values = HashSet::new();
    for index_0 in 0..buttons.len() {
        for index_1 in 0..buttons.len() {
            for index_2 in 0..buttons.len() {
                let current =
                    buttons[index_2].apply(buttons[index_1].apply(buttons[index_0].apply(0u32)));
                unique_values.insert(current);
            }
        }
    }

    let sum: u32 = unique_values.into_iter().sum();

    println!("Sum of unique: {sum}");

    // Need to check every button, keep track of the chains of numbers we create
    let mut numbers_to_try = vec![0u32];
    let mut exhausted_numbers = HashSet::new();
    let mut already_seen = HashSet::new();

    while !numbers_to_try.is_empty() {
        let number_to_try = numbers_to_try.pop().expect("Already checked if empty");

        // When we get a new number, check if we've exhausted it already
        if exhausted_numbers.contains(&number_to_try) {
            continue;
        }
        // Have not exhausted this number yet
        for button in &buttons {
            let output = button.apply(number_to_try);
            if output >= 10000 {
                // Only want 4 digit numbers!
                continue;
            }
            if !already_seen.contains(&output) {
                numbers_to_try.push(output);
                already_seen.insert(output);
            }
        }
        exhausted_numbers.insert(number_to_try);
    }

    let sum: u32 = exhausted_numbers.into_iter().sum();

    println!("Sum of unique: {sum}");

    Ok(())
}
