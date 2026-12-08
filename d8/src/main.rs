use common::read_in;

fn main() {
    let input = read_in("in.txt").expect("failed to read input");

    let seed = input[0].split_whitespace().nth(1).expect("missing seed");

    let start_index = input[1]
        .split_whitespace()
        .nth(2)
        .expect("missing start index")
        .parse::<usize>()
        .expect("failed to parse start index")
        - 1;

    let length = input[2]
        .split_whitespace()
        .nth(2)
        .expect("missing length")
        .parse::<usize>()
        .expect("failed to parse length");

    println!("Part 1:");

    let full_sequence = build_sequence(seed, start_index + length);

    println!(
        "Password: {}",
        &full_sequence[start_index..start_index + length]
    );

    println!("\nPart 2:");

    let part_2_start = 100_000_000_000_000u128 + start_index as u128;

    let password: String = (part_2_start..part_2_start + length as u128)
        .map(|i| get_char(seed, i))
        .collect();

    println!("Password: {}", password);
}

fn build_sequence(seed: &str, length: usize) -> String {
    let mut output = seed.to_string();
    let mut i = 0;

    while output.len() < length {
        output.push_str(&get_reverse_snip(&output, i));
        i += 1;
    }

    output
}

fn get_reverse_snip(input: &str, index: usize) -> String {
    input
        .chars()
        .skip(index)
        .take(index + 1)
        .collect::<String>()
        .chars()
        .rev()
        .collect()
}

fn get_char(seed: &str, mut index: u128) -> char {
    let seed_len = seed.len() as u128;

    loop {
        if index < seed_len {
            return seed.as_bytes()[index as usize] as char;
        }

        let offset = index - seed_len;

        let mut low = 1u128;
        let mut high = 1u128;

        while high * (high + 1) / 2 <= offset {
            high *= 2;
        }

        while low < high {
            let mid = low + (high - low) / 2;

            if mid * (mid + 1) / 2 > offset {
                high = mid;
            } else {
                low = mid + 1;
            }
        }

        let n = low;

        let chunk_start = (n - 1) * n / 2;
        let position_in_chunk = offset - chunk_start;

        index = 2 * n - 2 - position_in_chunk;
    }
}
