use common::read_in;
use std::collections::{HashMap, VecDeque};

fn main() {
    let input = read_in("in.txt").expect("failed to read input");

    let connections = parse_connections(&input);

    println!("Part 1: {}", find_middle(&connections));

    let (x, y) = find_coordinates(&connections);

    println!("Part 2: {},{}", x, y);
}

fn parse_connections(input: &Vec<String>) -> HashMap<i32, Vec<i32>> {
    let mut connections = HashMap::new();

    for line in input {
        if line.is_empty() {
            continue;
        }

        let (id, connected) = line.split_once('-').unwrap();
        let id: i32 = id.parse().unwrap();

        connections.entry(id).or_insert_with(Vec::new);

        for neighbor in connected.split(',') {
            let neighbor: i32 = neighbor.parse().unwrap();

            connections.entry(neighbor).or_insert_with(Vec::new);

            if !connections[&id].contains(&neighbor) {
                connections.get_mut(&id).unwrap().push(neighbor);
            }

            if !connections[&neighbor].contains(&id) {
                connections.get_mut(&neighbor).unwrap().push(id);
            }
        }
    }

    connections
}

fn get_distances(connections: &HashMap<i32, Vec<i32>>, start: i32) -> HashMap<i32, i32> {
    let mut distances = HashMap::new();
    let mut queue = VecDeque::new();

    distances.insert(start, 0);
    queue.push_back(start);

    while let Some(current) = queue.pop_front() {
        let distance = distances[&current];

        for neighbor in &connections[&current] {
            if !distances.contains_key(neighbor) {
                distances.insert(*neighbor, distance + 1);
                queue.push_back(*neighbor);
            }
        }
    }

    distances
}

fn find_middle(connections: &HashMap<i32, Vec<i32>>) -> i32 {
    let mut best_light = 0;
    let mut best_distance = i32::MAX;

    for light in connections.keys() {
        let distances = get_distances(connections, *light);
        let max_distance = *distances.values().max().unwrap();

        if max_distance < best_distance {
            best_distance = max_distance;
            best_light = *light;
        }
    }

    best_light
}

fn transform(dx: i32, dy: i32, swap: bool, sx: i32, sy: i32) -> (i32, i32) {
    let (x, y) = if swap { (dy, dx) } else { (dx, dy) };

    (x * sx, y * sy)
}

fn find_coordinates(connections: &HashMap<i32, Vec<i32>>) -> (i32, i32) {
    let side = (connections.len() as f64).sqrt() as i32;

    assert_eq!(
        (side * side) as usize,
        connections.len(),
        "Grid is not square"
    );

    let mut corners: Vec<i32> = connections
        .iter()
        .filter(|(_, neighbors)| neighbors.len() == 2)
        .map(|(&id, _)| id)
        .collect();

    corners.sort();

    assert_eq!(corners.len(), 4, "Expected exactly four corners");

    let c0 = corners[0];

    let from_c0 = get_distances(connections, c0);

    let adjacent: Vec<i32> = corners
        .iter()
        .copied()
        .filter(|&corner| corner != c0 && from_c0[&corner] == side - 1)
        .collect();

    assert_eq!(adjacent.len(), 2);

    let c1 = adjacent[0];
    let c3 = adjacent[1];

    let from_c1 = get_distances(connections, c1);
    let from_c3 = get_distances(connections, c3);

    let mut local = HashMap::new();

    for (&id, &d0) in &from_c0 {
        let d1 = from_c1[&id];
        let d3 = from_c3[&id];

        let x = (d0 - d1 + side - 1) / 2;
        let y = (d0 - d3 + side - 1) / 2;

        local.insert(id, (x, y));
    }

    let anchors = [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];

    let (x1, y1) = local[&1];
    let (x2, y2) = local[&2];
    let (x3, y3) = local[&3];

    for swap in [false, true] {
        for sx in [-1, 1] {
            for sy in [-1, 1] {
                let (dx2, dy2) = transform(x2 - x1, y2 - y1, swap, sx, sy);

                let (dx3, dy3) = transform(x3 - x1, y3 - y1, swap, sx, sy);

                let position2 = (47 + dx2, 30 + dy2);
                let position3 = (47 + dx3, 30 + dy3);

                if position2 == anchors[1].1 && position3 == anchors[2].1 {
                    let (tx, ty) = local[&2026];

                    let (dx, dy) = transform(tx - x1, ty - y1, swap, sx, sy);

                    return (47 + dx, 30 + dy);
                }
            }
        }
    }

    panic!("Could not determine grid orientation");
}
