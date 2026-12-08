use std::collections::{HashMap, VecDeque};

use advent_2026::read_input;

const DAY: u8 = 6;

fn parse(input: &str) -> HashMap<u64, Vec<u64>> {
    let mut graph: HashMap<u64, Vec<u64>> = HashMap::new();
    for line in input.lines() {
        let (light, others) = line.split_once('-').unwrap();
        let light: u64 = light.parse().unwrap();
        for other in others.split(',') {
            let other: u64 = other.parse().unwrap();
            graph.entry(light).or_default().push(other);
            graph.entry(other).or_default().push(light);
        }
    }

    graph
}

fn bfs(graph: &HashMap<u64, Vec<u64>>, starts: &[u64]) -> HashMap<u64, usize> {
    let mut dist: HashMap<u64, usize> = HashMap::new();
    let mut queue: VecDeque<u64> = VecDeque::new();

    for &light in starts {
        dist.insert(light, 0);
        queue.push_back(light);
    }

    while let Some(light) = queue.pop_front() {
        let d = dist[&light];
        for &next in &graph[&light] {
            if !dist.contains_key(&next) {
                dist.insert(next, d + 1);
                queue.push_back(next);
            }
        }
    }

    dist
}

fn dist_from_borders(graph: &HashMap<u64, Vec<u64>>) -> HashMap<u64, usize> {
    let border: Vec<u64> = graph
        .iter()
        .filter(|(_, neighbours)| neighbours.len() < 4)
        .map(|(&light, _)| light)
        .collect();

    bfs(graph, &border)
}

fn coords(graph: &HashMap<u64, Vec<u64>>) -> HashMap<u64, (i64, i64)> {
    let last = graph.len().isqrt() as i64 - 1;
    let corners: Vec<u64> = graph
        .iter()
        .filter(|(_, neighbours)| neighbours.len() == 2)
        .map(|(&light, _)| light)
        .collect();

    let from_a = bfs(graph, &[corners[0]]);
    let b = corners
        .iter()
        .copied()
        .find(|&c| from_a[&c] as i64 == last)
        .unwrap();
    let from_b = bfs(graph, &[b]);

    graph
        .keys()
        .map(|&light| {
            let da = from_a[&light] as i64;
            let db = from_b[&light] as i64;
            (light, ((da + db - last) / 2, (da - db + last) / 2))
        })
        .collect()
}

fn part1(input: &str) -> u64 {
    let graph = parse(input);
    let dist = dist_from_borders(&graph);
    let (&middle, _) = dist.iter().max_by_key(|&(_, &d)| d).unwrap();
    middle
}

fn locate(input: &str, targets: [(i64, i64); 3], light: u64) -> String {
    let pos = coords(&parse(input));

    for swap in [false, true] {
        for sx in [1, -1] {
            for sy in [1, -1] {
                let orient = |id: u64| {
                    let (r, c) = pos[&id];
                    let (x, y) = if swap { (c, r) } else { (r, c) };
                    (sx * x, sy * y)
                };

                let (x1, y1) = orient(1);
                let (dx, dy) = (targets[0].0 - x1, targets[0].1 - y1);

                let fits = [1, 2, 3].into_iter().zip(targets).all(|(id, target)| {
                    let (x, y) = orient(id);
                    (x + dx, y + dy) == target
                });

                if fits {
                    let (x, y) = orient(light);
                    return format!("{},{}", x + dx, y + dy);
                }
            }
        }
    }

    panic!("no orientation puts lights 1, 2 and 3 on their targets");
}

fn part2(input: &str) -> String {
    locate(input, [(47, 30), (29, 59), (56, 35)], 2026)
}

fn main() {
    let input = read_input(DAY);
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    const EXAMPLE: &str = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3\n";

    #[test]
    fn parse_example() {
        let graph = parse(EXAMPLE);
        assert_eq!(graph.len(), 9);
        assert_eq!(graph[&6].len(), 4); // middle
        assert_eq!(graph[&4].len(), 2); // corner, never starts a line
        assert_eq!(graph[&9].len(), 3); // edge
    }

    #[test]
    fn distances_example() {
        let dist = dist_from_borders(&parse(EXAMPLE));
        assert_eq!(dist.len(), 9);
        assert_eq!(dist[&6], 1);
        assert_eq!(dist[&4], 0);
        assert_eq!(dist[&9], 0);
    }

    #[test]
    fn bfs_from_one_light() {
        let dist = bfs(&parse(EXAMPLE), &[4]);
        assert_eq!(dist[&4], 0);
        assert_eq!(dist[&6], 2);
        assert_eq!(dist[&7], 4);
    }

    #[test]
    fn coords_example() {
        let graph = parse(EXAMPLE);
        let pos = coords(&graph);
        assert_eq!(pos[&6], (1, 1)); // the middle stays put in every orientation

        let distinct: HashSet<_> = pos.values().collect();
        assert_eq!(distinct.len(), 9);

        for (light, neighbours) in &graph {
            for next in neighbours {
                let (r1, c1) = pos[light];
                let (r2, c2) = pos[next];
                assert_eq!((r1 - r2).abs() + (c1 - c2).abs(), 1);
            }
        }
    }
}
