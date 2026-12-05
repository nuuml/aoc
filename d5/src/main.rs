use std::collections::{HashSet, VecDeque};

use common::read_in;

fn main() {
    let input = read_in("in.txt").expect("failed to read input");
    let buttons = get_buttons(&input[0]);

    let combinations = tree_out(buttons.clone());
    let result = run_combinations(combinations);
    println!("Part 1: {}", result);

    let results = reachable_numbers(&buttons);
    println!("Part 2: {}", results.iter().sum::<i64>());
}

fn get_buttons(input: &str) -> Vec<&str> {
    input
        .split('[')
        .filter_map(|s| s.split_once(']').map(|(text, _)| text))
        .collect()
}

fn tree_out(buttons: Vec<&str>) -> Vec<Vec<&str>> {
    let mut button_combinations: Vec<Vec<&str>> = Vec::new();

    for first in buttons.iter().copied() {
        if first.parse::<i32>().is_err() && !first.starts_with("0->") {
            continue;
        }

        for second in buttons.iter().copied() {
            for third in buttons.iter().copied() {
                button_combinations.push(vec![first, second, third]);
            }
        }
    }

    button_combinations
}

fn press_button(value: i64, button: &str) -> i64 {
    let next = if let Ok(number) = button.parse::<i64>() {
        value * 10 + number
    } else if let Some(number) = button.strip_prefix('*') {
        value * number.parse::<i64>().unwrap()
    } else if let Some(number) = button.strip_prefix('/') {
        value / number.parse::<i64>().unwrap()
    } else if button == "oct" {
        format!("{:o}", value).parse::<i64>().unwrap()
    } else if button == "bksp" {
        value / 10
    } else if let Some((from, to)) = button.split_once("->") {
        value.to_string().replace(from, to).parse::<i64>().unwrap()
    } else {
        value
    };

    if next > 9999 { value } else { next }
}

fn run_buttons(buttons: Vec<&str>) -> i64 {
    let mut value = 0;

    for button in buttons {
        value = press_button(value, button);
    }

    value
}

fn run_combinations(button_combinations: Vec<Vec<&str>>) -> i64 {
    let mut results = HashSet::new();

    for combinations in button_combinations {
        results.insert(run_buttons(combinations));
    }

    results.iter().sum()
}

fn reachable_numbers(buttons: &[&str]) -> HashSet<i64> {
    let mut visited = HashSet::from([0]);
    let mut queue = VecDeque::from([0]);

    while let Some(value) = queue.pop_front() {
        for button in buttons {
            let next = press_button(value, button);

            if visited.insert(next) {
                queue.push_back(next);
            }
        }
    }

    visited
}
