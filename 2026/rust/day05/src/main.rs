use std::{collections::HashSet, fs::read_to_string};

enum ButtonType {
    Digit(u8),
    Product(u8),
    Division(u8),
    Replace(u8, u8),
    Octal,
    Backspace,
}

fn parse_button(button: &str) -> ButtonType {
    let button = &button[1..button.len() - 1];
    match button.chars().next().unwrap() {
        '*' => ButtonType::Product(button[1..].parse().unwrap()),
        '/' => ButtonType::Division(button[1..].parse().unwrap()),
        'o' => ButtonType::Octal,
        'b' => ButtonType::Backspace,
        '0'..='9' => {
            if button.contains("-") {
                let mut s = button.split("->");
                ButtonType::Replace(
                    s.next().unwrap().parse().unwrap(),
                    s.next().unwrap().parse().unwrap(),
                )
            } else {
                ButtonType::Digit(button.parse().unwrap())
            }
        }
        _ => panic!(),
    }
}

fn dec2oct(mut n: u32) -> u32 {
    if n == 0 {
        return 0;
    }
    let mut acc = Vec::new();
    while n > 0 {
        acc.push(n % 8);
        n /= 8;
    }
    acc.iter().copied().rev().reduce(|a, b| a * 10 + b).unwrap()
}

fn replace(mut n: u32, left: u32, right: u32) -> u32 {
    if n == 0 && left == 0 {
        return right;
    } else if n == 0 {
        return 0;
    }
    let mut acc = Vec::new();
    while n > 0 {
        let v = n % 10;
        acc.push(if v == left { right } else { v });
        n /= 10;
    }
    acc.iter().copied().rev().reduce(|a, b| a * 10 + b).unwrap()
}

fn explore_part1(reached: &mut HashSet<u32>, current: u32, buttons: &[ButtonType], depth: u8) {
    if depth == 3 {
        return;
    }

    for button in buttons {
        let new_current = match button {
            ButtonType::Digit(d) => {
                if current == 0 {
                    *d as u32
                } else {
                    current * 10 + (*d as u32)
                }
            }
            ButtonType::Product(d) => current * *d as u32,
            ButtonType::Division(d) => current / *d as u32,
            ButtonType::Replace(left, right) => replace(current, *left as u32, *right as u32),
            ButtonType::Octal => dec2oct(current),
            ButtonType::Backspace => current / 10,
        };
        reached.insert(new_current);
        explore_part1(reached, new_current, buttons, depth + 1);
    }
}

fn part1() {
    let input: Vec<ButtonType> = read_to_string("input.txt")
        .unwrap()
        .trim()
        .split(' ')
        .map(parse_button)
        .collect();
    let mut reached = HashSet::new();
    explore_part1(&mut reached, 0, &input, 0);
    println!("{}", reached.iter().sum::<u32>());
}

fn explore_part2(reached: &mut HashSet<u32>, current: u32, buttons: &[ButtonType]) {
    for button in buttons {
        let new_current = match button {
            ButtonType::Digit(d) => {
                if current == 0 {
                    *d as u32
                } else {
                    current * 10 + (*d as u32)
                }
            }
            ButtonType::Product(d) => current * *d as u32,
            ButtonType::Division(d) => current / *d as u32,
            ButtonType::Replace(left, right) => replace(current, *left as u32, *right as u32),
            ButtonType::Octal => dec2oct(current),
            ButtonType::Backspace => current / 10,
        };
        if new_current / 10000 > 0 || reached.contains(&new_current) {
            continue;
        }
        reached.insert(new_current);
        explore_part2(reached, new_current, buttons);
    }
}

fn part2() {
    let input: Vec<ButtonType> = read_to_string("input.txt")
        .unwrap()
        .trim()
        .split(' ')
        .map(parse_button)
        .collect();
    let mut reached = HashSet::new();
    explore_part2(&mut reached, 0, &input);
    println!("{}", reached.iter().sum::<u32>());
}

fn main() {
    part1();
    part2();
}
