use std::{
    collections::{BinaryHeap, HashMap, VecDeque},
    fs::read_to_string,
};

fn strip2center(graph: &mut HashMap<u32, Vec<u32>>) {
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
}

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

    strip2center(&mut graph);
    for (&i, _) in graph.iter() {
        println!("{}", i);
    }
}

fn distances(graph: &HashMap<u32, Vec<u32>>, start: u32) -> HashMap<u32, u32> {
    let mut graph = graph.clone();
    let mut result = HashMap::new();
    let mut queue = VecDeque::new();
    queue.push_back((start, 0));

    while !queue.is_empty() {
        let (current, cost) = queue.pop_front().unwrap();
        let to_remove_from = match graph.get(&current) {
            Some(inner) => inner.iter().copied().collect::<Vec<u32>>(),
            None => continue,
        };
        result.insert(current, cost);

        for rf in to_remove_from {
            queue.push_back((rf, cost + 1));
            graph.get_mut(&rf).unwrap().retain(|&v| v != current);
        }
        graph.remove(&current);
    }

    result
}

enum Direction {
    N,
    NE,
    E,
    SE,
    S,
    SW,
    W,
    NW,
}

#[derive(PartialEq, Eq)]
struct PrioNode {
    distance: u32,
    id: u32,
    neighbor: u32,
}

impl PartialOrd for PrioNode {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(
            self.distance
                .partial_cmp(&other.distance)
                .unwrap()
                .reverse(),
        )
    }
}

impl Ord for PrioNode {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.partial_cmp(other).unwrap()
    }
}

// Init: Push IDs of known coords in queue.
//
// On next node: Try to calculate coords for both adjacent IDs and diagonal IDs. Adjacent won't be
// able to be evaluated right away, we'll have to evaluate diagonally first, then we can use that
// information to evaluate adjacent IDs as well. That's because diagonally we can be sure if it's
// either +2 or -2. With a +1 or -1 it could be a movement in either the X or Y axis.
fn search_path(
    graph: &HashMap<u32, Vec<u32>>,
    anchor_distances: &[HashMap<u32, u32>; 3],
    center_distance: &HashMap<u32, u32>,
) {
    let mut coords = HashMap::new();
    coords.insert(1, (47, 30));
    coords.insert(2, (29, 59));
    coords.insert(3, (56, 35));

    // Get rid of prio-queue and just use a normal queue?
    let mut queue: BinaryHeap<PrioNode> = BinaryHeap::new();
    for i in 1..=3 {
        for next in graph.get(&i).unwrap().iter() {
            let dist = *center_distance.get(next).unwrap();
            queue.push(PrioNode {
                distance: dist,
                id: *next,
                neighbor: i,
            });
        }
    }

    while !queue.is_empty() {
        let PrioNode {
            distance: _,
            id: current,
            neighbor,
        } = queue.pop().unwrap();

        // TODO: Queue diagonally as well otherwise we won't be able advance the frontier
        for next in graph
            .get(&current)
            .unwrap()
            .iter()
            .filter(|&&v| v != neighbor)
        {
            queue.push(PrioNode {
                distance: *center_distance.get(next).unwrap(),
                id: *next,
                neighbor: current,
            });
        }
    }
}

fn part2() {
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

    let mut center = graph.clone();
    strip2center(&mut center);
    let center = center.iter().map(|(&i, _)| i).reduce(|a, _| a).unwrap();

    let center_distance = distances(&graph, center);
    let anchor_distances = [
        distances(&graph, 1),
        distances(&graph, 2),
        distances(&graph, 3),
    ];
    search_path(&graph, &anchor_distances, &center_distance);
}

fn main() {
    part1();
    part2();
}
