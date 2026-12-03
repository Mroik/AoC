use std::{collections::HashSet, fs::read_to_string};

fn part1() {
    let map: Vec<Vec<char>> = read_to_string("input.txt")
        .unwrap()
        .trim()
        .lines()
        .map(|line| line.chars().collect())
        .collect();

    let mut many = 0;
    let map_len = map.len();
    for y in 0..map_len - 1 {
        for x in 0..map_len - 1 {
            if map[y][x] == '.' {
                continue;
            }

            for i in 1..(map_len - x.max(y)) {
                if map[y][x + i] == '#' && map[y + i][x] == '#' && map[y + i][x + i] == '#' {
                    many += 1;
                }
            }
        }
    }
    println!("{}", many);
}

fn part2() {
    let map: Vec<Vec<char>> = read_to_string("input.txt")
        .unwrap()
        .trim()
        .lines()
        .map(|line| line.chars().collect())
        .collect();

    let mut many = 0;
    let map_len = map.len();
    let mut visited = HashSet::new();
    for y in 0..map_len - 1 {
        for x in 0..map_len - 1 {
            if map[y][x] == '.' {
                continue;
            }

            for y2 in y..map_len {
                for x2 in x..map_len {
                    if x == x2 && y == y2 {
                        continue;
                    }

                    if visited.contains(&((x, y), (x2, y2))) {
                        continue;
                    }

                    // Bounds check only works because map size is way smaller than usize::MAX
                    if map[y2][x2] == '#'
                        && y2 + x2 - x < map_len
                        && x2 - (y2 - y) < map_len
                        && map[y2 + x2 - x][x2 - (y2 - y)] == '#'
                        && y + x2 - x < map_len
                        && x - (y2 - y) < map_len
                        && map[y + x2 - x][x - (y2 - y)] == '#'
                    {
                        many += 1;
                        visited.insert(((x, y), (x2, y2)));
                        visited.insert(((x2, y2), (x2 - (y2 - y), y2 + x2 - x)));
                        visited.insert(((x2 - (y2 - y), y2 + x2 - x), (x - (y2 - y), y + x2 - x)));
                        visited.insert(((x - (y2 - y), y + x2 - x), (x, y)));
                    }
                }
            }
        }
    }
    println!("{}", many);
}

fn main() {
    part1();
    part2();
}
