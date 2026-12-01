use std::fs::read_to_string;

fn part1() {
    let mut input: Vec<u32> = read_to_string("input.txt")
        .unwrap()
        .trim()
        .split('\n')
        .map(|line| line.parse().unwrap())
        .collect();
    input.sort();
    let mut acc = Vec::new();
    let mut current = input.first().copied().unwrap();
    let mut many = 1;
    for &x in input.iter().skip(1) {
        if current == x {
            many += 1;
            continue;
        }
        acc.push((current, many));
        current = x;
        many = 1;
    }
    acc.push((current, many));
    acc.sort_by_key(|x| x.1);
    let ris: u32 = acc.iter().rev().take(3).map(|x| x.0).product();
    println!("{}", ris);
}

fn part2() {
    let mut input: Vec<u32> = read_to_string("input.txt")
        .unwrap()
        .trim()
        .split('\n')
        .map(|line| line.parse().unwrap())
        .collect();
    input.sort();
    let mut acc = Vec::new();
    let mut current = input.first().copied().unwrap();
    let mut many = 1;
    for &x in input.iter().skip(1) {
        if current == x {
            many += 1;
            continue;
        }
        acc.push((current, many));
        current = x;
        many = 1;
    }
    acc.push((current, many));
    acc.sort_by_key(|x| x.1);
    let ris: u32 = acc.iter().take(3).map(|x| x.0).product();
    println!("{}", ris);
}

fn main() {
    part1();
    part2();
}
