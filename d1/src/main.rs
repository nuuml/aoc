use common::read_in;
use std::collections::HashMap;

fn main() {
    let input = read_in("in.txt")
        .expect("failed to read input");  
    let sorted = count_and_sort(&input);
    let a1 = parse_and_multiply(&sorted[sorted.len() - 3..].to_vec());
    let a2 = parse_and_multiply(&sorted[..3].to_vec());
    println!("Answer 1: {}", a1);
    println!("Answer 2: {}", a2)

}

fn count_and_sort(directions: &Vec<String>) -> Vec<(String, i32)> {
    let mut counts = HashMap::<String, i32>::new();
    for entry in directions {
        *counts.entry(entry.to_string()).or_insert(0) += 1
    }
    let mut entries: Vec<_> = counts.into_iter().collect();
    entries.sort_by(|a, b| a.1.cmp(&b.1));
    return entries
}

fn parse_and_multiply(list: &Vec<(String, i32)>) -> i32 {
    let mut answer = 1;
    for entry in list {
        answer = answer * entry.0.parse::<i32>().unwrap();
    }
    return answer
}

