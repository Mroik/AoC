use std::{
    cmp::Ordering,
    collections::{HashMap, VecDeque},
    fs::read_to_string,
};

enum CoordType {
    At(i32, i32),
    From(i32, i32, String),
    Between(String, String),
}

struct CoordInstructions {
    name: String,
    loc: CoordType,
}

fn part1() {
    let mut coordinates = HashMap::new();
    let mut locations: Vec<CoordInstructions> = read_to_string("input.txt")
        .unwrap()
        .trim()
        .lines()
        .map(|line| {
            let mut it = line.trim().split(" is ");
            let name = it.next().unwrap();
            let rest = it.next().unwrap();
            if rest.contains("at") {
                let mut it = rest.split(' ').skip(1).next().unwrap().split(',');
                let x = it.next().unwrap().parse().unwrap();
                let y = it.next().unwrap().parse().unwrap();
                CoordInstructions {
                    name: String::from(name),
                    loc: CoordType::At(x, y),
                }
            } else if rest.contains("from") {
                let mut it = rest.split(" from ");
                let mut coord = it.next().unwrap().split(',');
                let x = coord.next().unwrap().parse().unwrap();
                let y = coord.next().unwrap().parse().unwrap();
                let relative_to = it.next().unwrap();
                CoordInstructions {
                    name: String::from(name),
                    loc: CoordType::From(x, y, String::from(relative_to)),
                }
            } else if rest.contains("between") {
                let mut it = rest[8..].split(" and ");
                let left = it.next().unwrap();
                let right = it.next().unwrap();
                CoordInstructions {
                    name: String::from(name),
                    loc: CoordType::Between(String::from(left), String::from(right)),
                }
            } else {
                panic!();
            }
        })
        .collect();

    locations.sort_by(|a, b| match (&a.loc, &b.loc) {
        (CoordType::At(_, _), CoordType::From(_, _, _)) => Ordering::Greater,
        (CoordType::At(_, _), CoordType::Between(_, _)) => Ordering::Greater,
        (CoordType::From(_, _, _), CoordType::At(_, _)) => Ordering::Less,
        (CoordType::From(_, _, _), CoordType::Between(_, _)) => Ordering::Greater,
        (CoordType::Between(_, _), CoordType::At(_, __)) => Ordering::Less,
        (CoordType::Between(_, _), CoordType::From(_, _, _)) => Ordering::Less,
        _ => Ordering::Equal,
    });

    loop {
        let cd = locations.pop().unwrap();
        if let CoordInstructions {
            name,
            loc: CoordType::At(x, y),
        } = cd
        {
            coordinates.insert(name, (x, y));
        } else {
            locations.push(cd);
            break;
        }
    }

    locations.reverse();
    let mut locations = VecDeque::from(locations);
    let mut many = 0;
    while !locations.is_empty() {
        if many == locations.len() {
            break;
        }

        let CoordInstructions { name, loc } = locations.pop_front().unwrap();
        let coord = match &loc {
            CoordType::From(x, y, relative_to) => {
                if let Some((xr, yr)) = coordinates.get(relative_to) {
                    Some((xr + x, yr + y))
                } else {
                    None
                }
            }
            CoordType::Between(left, right) => {
                if let (Some((xl, yl)), Some((xr, yr))) =
                    (coordinates.get(left), coordinates.get(right))
                {
                    Some(((xl + xr) / 2, (yl + yr) / 2))
                } else {
                    None
                }
            }
            _ => panic!(),
        };

        if let Some(coord) = coord {
            coordinates.insert(name, coord);
            many = 0;
        } else {
            many += 1;
            locations.push_back(CoordInstructions { name, loc });
        }
    }

    let result = coordinates.get("SHOVEL").unwrap();
    println!("{},{}", result.0, result.1);
}

fn main() {
    part1();
}
