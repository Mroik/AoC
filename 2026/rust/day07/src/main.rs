use std::{
    cmp::Ordering,
    collections::{HashMap, VecDeque},
    fs::read_to_string,
};

#[derive(Debug, Clone)]
enum CoordType {
    At(i32, i32),
    From(i32, i32, String),
    Between(String, String),
}

#[derive(Debug, Clone)]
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

fn part2() {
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

    let mut from_table = HashMap::new();
    locations.iter().for_each(|i| match i {
        CoordInstructions {
            name,
            loc: CoordType::From(x, y, r),
        } => {
            from_table.insert((name.clone(), r.clone()), (*x, *y));
            from_table.insert((r.clone(), name.clone()), (-x, -y));
        }
        _ => (),
    });

    locations.reverse();
    let mut locations = VecDeque::from(locations);
    let mut many = 0;
    while !locations.is_empty() {
        if many == locations.len() {
            break;
        }

        let CoordInstructions { name, loc } = locations.pop_front().unwrap();
        match &loc {
            CoordType::From(x, y, relative_to) => {
                if let Some((xr, yr)) = coordinates.get(relative_to) {
                    coordinates.insert(name, (xr + x, yr + y));
                    many = 0;
                } else if let Some((xa, ya)) = coordinates.get(&name) {
                    coordinates.insert(String::from(relative_to), (xa - x, ya - y));
                    many = 0;
                } else {
                    locations.push_back(CoordInstructions { name, loc });
                    many += 1;
                }
            }
            CoordType::Between(left, right) => {
                let cleft = coordinates.get(left).copied();
                let cmiddle = coordinates.get(&name).copied();
                let cright = coordinates.get(right).copied();

                match (cleft, cmiddle, cright) {
                    (None, Some((xm, ym)), Some((xr, yr))) => {
                        let dist = (xr - xm, yr - ym);
                        let coord = (xr - 2 * dist.0, yr - 2 * dist.1);
                        coordinates.insert(left.clone(), coord);
                        many = 0;
                    }
                    (Some((xl, yl)), None, Some((xr, yr))) => {
                        let coord = ((xl + xr) / 2, (yl + yr) / 2);
                        coordinates.insert(name, coord);
                        many = 0;
                    }
                    (Some((xl, yl)), Some((xm, ym)), None) => {
                        let dist = (xm - xl, ym - yl);
                        let coord = (xl + 2 * dist.0, yl + 2 * dist.1);
                        coordinates.insert(right.clone(), coord);
                        many = 0;
                    }
                    (Some((xl, yl)), None, None)
                        if let Some((x, y)) = from_table.get(&(right.clone(), name.clone())) =>
                    {
                        coordinates.insert(name, (xl + x, yl + y));
                        coordinates.insert(right.clone(), (xl + 2 * x, yl + 2 * y));
                        many = 0;
                    }
                    (None, Some((xm, ym)), None)
                        if let Some((x, y)) = from_table.get(&(left.clone(), name.clone())) =>
                    {
                        coordinates.insert(left.clone(), (xm + x / 2, ym + y / 2));
                        coordinates.insert(right.clone(), (xm - x / 2, ym - y / 2));
                        many = 0;
                    }
                    (None, None, Some((xr, yr)))
                        if let Some((x, y)) = from_table.get(&(left.clone(), name.clone())) =>
                    {
                        coordinates.insert(name, (xr + x, yr + y));
                        coordinates.insert(left.clone(), (xr + 2 * x, yr + 2 * y));
                        many = 0;
                    }
                    _ => {
                        locations.push_back(CoordInstructions { name, loc });
                        many += 1;
                    }
                }
            }
            _ => panic!(),
        }
    }

    println!(
        "{:?}",
        locations
            .iter()
            .filter(|c| match c {
                CoordInstructions {
                    name: _,
                    loc: CoordType::From(_, _, _),
                } => true,
                _ => false,
            })
            .cloned()
            .collect::<Vec<CoordInstructions>>()
    );
    let result = coordinates.get("X").unwrap();
    println!("{},{}", result.0, result.1);
}

fn main() {
    part1();
    part2();
}
