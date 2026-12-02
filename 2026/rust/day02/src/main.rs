use std::fs::read_to_string;

fn pos(c: char) -> i32 {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!(),
    }
}

fn part1() {
    let mut current = 0;
    let mut traveled = 0;
    for c in read_to_string("input.txt").unwrap().trim().chars() {
        let cur = pos(c) - current;
        traveled += cur;
        if cur <= 0 {
            traveled += 6;
        }
        current = pos(c);
    }
    println!("{}", traveled);
}

fn part2() {
    let mut colors = [0; 6];
    let mut traveled = 0;
    let mut current = 0;
    for c in read_to_string("input.txt").unwrap().trim().chars() {
        colors[pos(c) as usize] += 1;
    }

    for i in (0..1 as i32).chain((1..6).rev()) {
        if colors[i as usize] > 0 {
            let cur = i - current;
            traveled += cur;
            if cur <= 0 {
                traveled += 6;
            }
            colors[i as usize] -= 1;
            traveled += colors[i as usize] * 6;
            colors[i as usize] = 0;
            current = i;
        }
    }
    println!("{}", traveled);
}

fn main() {
    part1();
    part2();
}
