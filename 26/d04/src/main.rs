use common::{get_input_file, read_from_file};

fn can_subsequence_repeat(sequence: &str, subsequence_len: usize) -> bool {
    let mut subsequence = sequence[..subsequence_len].to_string().into_bytes();
    let sequence = sequence.as_bytes();
    for index in 0..sequence.len() {
        let subsequence_index = index % subsequence_len;

        if subsequence[subsequence_index] == b'?' && sequence[index] != b'?' {
            subsequence[subsequence_index] = sequence[index];
        }

        if sequence[index] != b'?'
            && subsequence[subsequence_index] != b'?'
            && sequence[index] != subsequence[subsequence_index]
        {
            return false;
        }
    }
    true
}

fn main() -> std::io::Result<()> {
    let filepath = get_input_file()?;
    let raw_lines = read_from_file(&filepath)?;

    println!("Found {} lines", raw_lines.len());

    let mut cost = 0usize;

    for line in &raw_lines {
        for possible_length in 1..=line.len() {
            if can_subsequence_repeat(line, possible_length) {
                cost += possible_length;
                break;
            }
        }
    }

    println!("Cost: {cost}");

    let line = raw_lines.concat();

    for possible_length in 1..=line.len() {
        if can_subsequence_repeat(&line, possible_length) {
            println!("Cost: {possible_length}");
            break;
        }
    }

    Ok(())
}
