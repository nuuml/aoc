use common::read_in;

fn main() {
    let input = read_in("in.txt").expect("failed to read input");
    println!("Part1: {}", fix_receipts(&input));
    println!("Part2: {}", fix_receipts(&[input.join("")].to_vec()));
}

fn fix_receipts(input: &Vec<String>) -> i32 {
    let mut total = 0;
    for line in input {
        total += get_pattern_size(line);
    }
    total
}

fn get_pattern_size(line: &str) -> i32 {
    let mut pattern_size = 1;

    while pattern_size <= line.len() {
        let mut pattern = vec![None; pattern_size];
        let mut valid = true;

        for (i, char) in line.chars().enumerate() {
            if char == '?' {
                continue;
            }

            let index = i % pattern_size;

            if let Some(c) = pattern[index] {
                if c != char {
                    valid = false;
                    break;
                }
            } else {
                pattern[index] = Some(char);
            }
        }

        if valid {
            return pattern_size as i32;
        }

        pattern_size += 1;
    }

    line.len() as i32
}
