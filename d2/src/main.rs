use common::read_in;

fn main() {
    let input = read_in("in.txt").expect("failed to read input");
    println!("Part 1: {:?}", travel(&input[0]));
    println!("Part 2: {:?}", greedy_travel(&input[0]));
}

fn get_position(point: char) -> i32 {
    match point {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Invalid point"),
    }
}

fn travel(input: &str) -> i32 {
    let mut last_position = 'r';
    let mut total_distance = 0;
    for char in input.chars() {
        let position = get_position(char);
        let last_position_index = get_position(last_position);
        let distance = (position - last_position_index).rem_euclid(6);
        total_distance += if distance == 0 { 6 } else { distance };
        last_position = char;
    }

    total_distance
}

fn count_colors(input: &str) -> [i32; 6] {
    let mut color_count = [0; 6];
    for char in input.chars() {
        let position = get_position(char);
        color_count[position as usize] += 1;
    }
    color_count
}

fn greedy_travel(input: &str) -> i32 {
    let color_count = count_colors(input);

    let base_distance: i32 = color_count
        .iter()
        .map(|&count| (count - 1).max(0) * 6)
        .sum();

    let mut colors: Vec<usize> = (0..6).filter(|&i| color_count[i] > 0).collect();

    fn find_best_order(
        colors: &mut Vec<usize>,
        start: usize,
        last_position: i32,
        distance: i32,
        best: &mut i32,
    ) {
        if start == colors.len() {
            *best = (*best).max(distance);
            return;
        }

        for i in start..colors.len() {
            colors.swap(start, i);

            let next_position = colors[start] as i32;
            let movement = (next_position - last_position).rem_euclid(6);
            let movement = if movement == 0 { 6 } else { movement };

            find_best_order(colors, start + 1, next_position, distance + movement, best);

            colors.swap(start, i);
        }
    }

    let mut best_transition_distance = 0;

    find_best_order(&mut colors, 0, 0, 0, &mut best_transition_distance);

    base_distance + best_transition_distance
}
