use std::collections::HashMap;

use common::read_in;

type Coordinate = (i64, i64);

#[derive(Clone, Debug)]
enum Instruction {
    Absolute {
        name: String,
        coordinate: Coordinate,
    },
    Relative {
        name: String,
        origin: String,
        offset: Coordinate,
    },
    Between {
        name: String,
        first: String,
        second: String,
    },
}

fn main() {
    let input = read_in("in.txt").expect("failed to read input");

    let instructions = parse_instructions(&input);
    let locations = resolve_all(&instructions);

    report("SHOVEL", &instructions, &locations);

    report("X", &instructions, &locations);
}

fn report(target: &str, instructions: &[Instruction], locations: &HashMap<String, Coordinate>) {
    if let Some(c) = locations.get(target) {
        println!("{}: {},{}", target, c.0, c.1);
        return;
    }

    match solve_target(target, instructions, locations) {
        Ok(c) => println!("{}: {},{}", target, c.0, c.1),
        Err(reason) => println!("{} could not be resolved: {}", target, reason),
    }
}

fn parse_instructions(input: &[String]) -> Vec<Instruction> {
    let mut instructions = Vec::new();

    for line in input {
        let parts: Vec<&str> = line.split_whitespace().collect();

        if parts.len() < 4 {
            continue;
        }

        let name = parts[0].to_string();

        if parts[2] == "at" {
            instructions.push(Instruction::Absolute {
                name,
                coordinate: parse_pair(parts[3]),
            });
        } else if parts.len() >= 5 && parts[3] == "from" {
            instructions.push(Instruction::Relative {
                name,
                origin: parts[4].to_string(),
                offset: parse_pair(parts[2]),
            });
        } else if parts.len() >= 6 && parts[2] == "between" {
            instructions.push(Instruction::Between {
                name,
                first: parts[3].to_string(),
                second: parts[5].to_string(),
            });
        }
    }

    instructions
}

fn parse_pair(value: &str) -> Coordinate {
    let values: Vec<i64> = value
        .split(',')
        .map(|n| n.trim().parse().expect("invalid coordinate"))
        .collect();

    (values[0], values[1])
}

fn resolve_all(instructions: &[Instruction]) -> HashMap<String, Coordinate> {
    let mut locations = HashMap::new();

    loop {
        let mut progress = false;

        for instruction in instructions {
            progress |= try_resolve(instruction, &mut locations);
        }

        if !progress {
            return locations;
        }
    }
}

fn try_resolve(instruction: &Instruction, locations: &mut HashMap<String, Coordinate>) -> bool {
    match instruction {
        Instruction::Absolute { name, coordinate } => {
            if locations.contains_key(name) {
                false
            } else {
                locations.insert(name.clone(), *coordinate);
                true
            }
        }

        Instruction::Relative {
            name,
            origin,
            offset,
        } => match (locations.get(name).copied(), locations.get(origin).copied()) {
            (None, Some(o)) => {
                locations.insert(name.clone(), (o.0 + offset.0, o.1 + offset.1));
                true
            }
            (Some(n), None) => {
                locations.insert(origin.clone(), (n.0 - offset.0, n.1 - offset.1));
                true
            }
            _ => false,
        },

        Instruction::Between {
            name,
            first,
            second,
        } => {
            let m = locations.get(name).copied();
            let a = locations.get(first).copied();
            let b = locations.get(second).copied();

            match (m, a, b) {
                (None, Some(a), Some(b)) => {
                    assert!(
                        (a.0 + b.0) % 2 == 0 && (a.1 + b.1) % 2 == 0,
                        "non-integer midpoint for {}",
                        name
                    );
                    locations.insert(name.clone(), ((a.0 + b.0) / 2, (a.1 + b.1) / 2));
                    true
                }
                (Some(m), None, Some(b)) => {
                    locations.insert(first.clone(), (2 * m.0 - b.0, 2 * m.1 - b.1));
                    true
                }
                (Some(m), Some(a), None) => {
                    locations.insert(second.clone(), (2 * m.0 - a.0, 2 * m.1 - a.1));
                    true
                }
                _ => false,
            }
        }
    }
}

const PRIMES: [u64; 2] = [(1 << 61) - 1, 1_000_000_007];

type Equation = (Vec<(String, i64)>, Coordinate);

fn equations(instructions: &[Instruction]) -> Vec<Equation> {
    instructions
        .iter()
        .map(|instruction| match instruction {
            Instruction::Absolute { name, coordinate } => (vec![(name.clone(), 1)], *coordinate),
            Instruction::Relative {
                name,
                origin,
                offset,
            } => (vec![(name.clone(), 1), (origin.clone(), -1)], *offset),
            Instruction::Between {
                name,
                first,
                second,
            } => (
                vec![(name.clone(), 2), (first.clone(), -1), (second.clone(), -1)],
                (0, 0),
            ),
        })
        .collect()
}

fn solve_target(
    target: &str,
    instructions: &[Instruction],
    locations: &HashMap<String, Coordinate>,
) -> Result<Coordinate, String> {
    let eqs = equations(instructions);
    let a = solve_mod(PRIMES[0], target, &eqs, locations)?;
    let b = solve_mod(PRIMES[1], target, &eqs, locations)?;

    if a != b {
        return Err("the solution is not an integer coordinate".to_string());
    }
    Ok(a)
}

struct Row {
    coeffs: HashMap<usize, u64>,
    rhs: [u64; 2],
}

fn solve_mod(
    p: u64,
    target: &str,
    eqs: &[Equation],
    locations: &HashMap<String, Coordinate>,
) -> Result<Coordinate, String> {
    let mut vars: HashMap<String, usize> = HashMap::new();
    let mut pivot_rows: Vec<(usize, Row)> = Vec::new(); // (pivot column, row)
    let mut pivot_of: HashMap<usize, usize> = HashMap::new(); // column -> index in pivot_rows

    for (terms, rhs) in eqs {
        let mut row = Row {
            coeffs: HashMap::new(),
            rhs: [to_mod(rhs.0, p), to_mod(rhs.1, p)],
        };

        for (name, c) in terms {
            if let Some(known) = locations.get(name) {
                // Move known points to the right-hand side.
                row.rhs[0] = sub(row.rhs[0], mul(to_mod(*c, p), to_mod(known.0, p), p), p);
                row.rhs[1] = sub(row.rhs[1], mul(to_mod(*c, p), to_mod(known.1, p), p), p);
            } else {
                let next = vars.len();
                let v = *vars.entry(name.clone()).or_insert(next);
                let e = row.coeffs.entry(v).or_insert(0);
                *e = add(*e, to_mod(*c, p), p);
            }
        }
        row.coeffs.retain(|_, c| *c != 0);

        reduce(&mut row, &pivot_rows, &pivot_of, p);

        if row.coeffs.is_empty() {
            if row.rhs != [0, 0] {
                return Err("the instructions contradict each other".to_string());
            }
            continue;
        }

        let (&col, &c) = row.coeffs.iter().next().unwrap();
        let inv_c = inv(c, p);
        for value in row.coeffs.values_mut() {
            *value = mul(*value, inv_c, p);
        }
        row.rhs = [mul(row.rhs[0], inv_c, p), mul(row.rhs[1], inv_c, p)];

        pivot_of.insert(col, pivot_rows.len());
        pivot_rows.push((col, row));
    }

    let target_var = *vars
        .get(target)
        .ok_or_else(|| format!("{} does not appear in any instruction", target))?;

    let mut probe = Row {
        coeffs: HashMap::from([(target_var, 1)]),
        rhs: [0, 0],
    };
    reduce(&mut probe, &pivot_rows, &pivot_of, p);

    if !probe.coeffs.is_empty() {
        return Err("not enough information to pin it down".to_string());
    }

    Ok((
        from_mod(sub(0, probe.rhs[0], p), p),
        from_mod(sub(0, probe.rhs[1], p), p),
    ))
}

fn reduce(row: &mut Row, pivot_rows: &[(usize, Row)], pivot_of: &HashMap<usize, usize>, p: u64) {
    loop {
        let next = row
            .coeffs
            .keys()
            .filter_map(|col| pivot_of.get(col).copied())
            .min();

        let Some(i) = next else { return };
        let (col, pivot) = &pivot_rows[i];
        let factor = row.coeffs[col];

        for (&c, &v) in &pivot.coeffs {
            let e = row.coeffs.entry(c).or_insert(0);
            *e = sub(*e, mul(factor, v, p), p);
        }
        row.rhs[0] = sub(row.rhs[0], mul(factor, pivot.rhs[0], p), p);
        row.rhs[1] = sub(row.rhs[1], mul(factor, pivot.rhs[1], p), p);
        row.coeffs.retain(|_, c| *c != 0);
    }
}

fn to_mod(v: i64, p: u64) -> u64 {
    v.rem_euclid(p as i64) as u64
}

fn from_mod(v: u64, p: u64) -> i64 {
    if v > p / 2 {
        v as i64 - p as i64
    } else {
        v as i64
    }
}

fn add(a: u64, b: u64, p: u64) -> u64 {
    ((a as u128 + b as u128) % p as u128) as u64
}

fn sub(a: u64, b: u64, p: u64) -> u64 {
    ((a as u128 + p as u128 - b as u128) % p as u128) as u64
}

fn mul(a: u64, b: u64, p: u64) -> u64 {
    ((a as u128 * b as u128) % p as u128) as u64
}

fn inv(a: u64, p: u64) -> u64 {
    let (mut base, mut exp, mut result) = (a, p - 2, 1u64);
    while exp > 0 {
        if exp & 1 == 1 {
            result = mul(result, base, p);
        }
        base = mul(base, base, p);
        exp >>= 1;
    }
    result
}
