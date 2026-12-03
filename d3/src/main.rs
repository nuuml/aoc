use common::read_in;
use std::collections::HashSet;

fn main() {
    let input = read_in("in.txt").expect("failed to read input");
    println!("Part1: {} Squares", walk(&input));
    println!("Part2: {} Squares", walk_with_twists(&input));
}

fn walk(map: &Vec<String>) -> i32 {
    let mut squares = 0;

    for row in map.iter().enumerate() {
        for character in row.1.char_indices() {
            if character.1 == '#' {
                squares += walk_right(map, row.0 as i32, character.0 as i32);
            }
        }
    }

    squares
}

fn walk_right(map: &Vec<String>, row: i32, col: i32) -> i32 {
    let mut int_col = col + 1;
    let mut squares = 0;

    while int_col < map[row as usize].len() as i32 {
        if map[row as usize].chars().nth(int_col as usize).unwrap() == '#' {
            let distance = int_col - col;

            if map.len() > row as usize + distance as usize
                && map[row as usize + distance as usize].len() > int_col as usize
            {
                if map[row as usize + distance as usize]
                    .chars()
                    .nth(col as usize)
                    .unwrap()
                    == '#'
                {
                    if map[row as usize + distance as usize]
                        .chars()
                        .nth(int_col as usize)
                        .unwrap()
                        == '#'
                    {
                        squares += 1;
                    }
                }
            }
        }

        int_col += 1;
    }

    squares
}

fn collect_trees(map: &Vec<String>) -> Vec<(i32, i32)> {
    let mut trees = Vec::new();

    for row in map.iter().enumerate() {
        for character in row.1.char_indices() {
            if character.1 == '#' {
                trees.push((row.0 as i32, character.0 as i32));
            }
        }
    }

    trees
}

fn walk_with_twists(map: &Vec<String>) -> i32 {
    let trees = collect_trees(map);
    let mut squares = HashSet::new();

    for i in 0..trees.len() {
        for j in (i + 1)..trees.len() {
            let a = trees[i];
            let b = trees[j];

            let corners = get_other_corners(a, b);

            for k in [0, 2] {
                let c = corners[k];
                let d = corners[k + 1];

                if is_tree(map, c) && is_tree(map, d) {
                    let mut square = [a, b, c, d];
                    square.sort_unstable();
                    squares.insert(square);
                }
            }
        }
    }

    squares.len() as i32
}

fn get_other_corners(a: (i32, i32), b: (i32, i32)) -> Vec<(i32, i32)> {
    let dx = b.0 - a.0;
    let dy = b.1 - a.1;

    vec![
        (a.0 - dy, a.1 + dx),
        (b.0 - dy, b.1 + dx),
        (a.0 + dy, a.1 - dx),
        (b.0 + dy, b.1 - dx),
    ]
}

fn is_tree(map: &Vec<String>, corner: (i32, i32)) -> bool {
    corner.0 >= 0
        && corner.1 >= 0
        && corner.0 < map.len() as i32
        && corner.1 < map[corner.0 as usize].len() as i32
        && map[corner.0 as usize]
            .chars()
            .nth(corner.1 as usize)
            .unwrap()
            == '#'
}
