use std::{collections::HashMap, fs::read_to_string};

fn part1() {
    let mut graph: HashMap<u32, Vec<u32>> = HashMap::new();
    for line in read_to_string("input.txt").unwrap().trim().lines() {
        let mut l = line.trim().split('-');
        let id: u32 = l.next().unwrap().parse().unwrap();
        if !graph.contains_key(&id) {
            graph.insert(id, Vec::new());
        }

        for r in l.next().unwrap().split(',') {
            let r = r.parse().unwrap();
            if !graph.contains_key(&r) {
                graph.insert(r, Vec::new());
            }

            let inner = graph.get_mut(&id).unwrap();
            if !inner.contains(&r) {
                inner.push(r);
            }

            let inner = graph.get_mut(&r).unwrap();
            if !inner.contains(&id) {
                inner.push(id);
            }
        }
    }

    let mut to_remove = Vec::new();
    while graph.len() > 1 {
        to_remove.clear();
        graph.iter().for_each(|(&i, v)| {
            if v.len() < 4 {
                to_remove.push(i);
            }
        });

        for id in to_remove.iter() {
            for r in graph.get(id).unwrap().iter().copied().collect::<Vec<u32>>() {
                graph.get_mut(&r).unwrap().retain(|v| v != id);
            }
            graph.remove(&id);
        }
    }

    for (&i, _) in graph.iter() {
        println!("{}", i);
    }
}

fn main() {
    part1();
}
