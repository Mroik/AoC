use std::fs::read_to_string;

fn part1() {
    let mut tot_inst = 0_u32;
    for barcode in read_to_string("input.txt").unwrap().trim().lines() {
        let mut min_size = None;
        'outer: for l in 1..barcode.len() {
            let mut con: Vec<char> = barcode[..l].chars().collect();
            let mut i = 0;
            for c in barcode.chars().skip(l) {
                if con[i] == '?' {
                    con[i] = c;
                    i = (i + 1) % l;
                    continue;
                }

                if c == '?' {
                    i = (i + 1) % l;
                    continue;
                }

                if con[i] != c {
                    continue 'outer;
                }

                i = (i + 1) % l;
            }
            min_size = Some(l);
            break 'outer;
        }
        if let Some(m) = min_size {
            tot_inst += m as u32;
        } else {
            tot_inst += barcode.len() as u32;
        }
    }
    println!("{}", tot_inst);
}

fn part2() {
    let mut min_size = None;
    let mut barcode = String::new();
    for line in read_to_string("input.txt").unwrap().trim().lines() {
        barcode.push_str(line);
    }

    'outer: for l in 1..barcode.len() {
        let mut con: Vec<char> = barcode[..l].chars().collect();
        let mut i = 0;
        for c in barcode.chars() {
            if con[i] == '?' {
                con[i] = c;
                i = (i + 1) % l;
                continue;
            }

            if c == '?' {
                i = (i + 1) % l;
                continue;
            }

            if con[i] != c {
                continue 'outer;
            }

            i = (i + 1) % l;
        }
        min_size = Some(l);
        break 'outer;
    }
    println!(
        "{}",
        if let Some(m) = min_size {
            m
        } else {
            barcode.len()
        }
    );
}

fn main() {
    part1();
    part2();
}
