use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};

use advent_2026::read_input;

const DAY: u8 = 10;

// Directions: 0 = up, 1 = down, 2 = left, 3 = right
const DIRS: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

fn neighbor(grid: &[&[u8]], r: usize, c: usize, d: usize) -> Option<(usize, usize)> {
    let nr = r.checked_add_signed(DIRS[d].0)?;
    let nc = c.checked_add_signed(DIRS[d].1)?;
    if nr < grid.len() && nc < grid[0].len() && grid[nr][nc] != b'#' {
        Some((nr, nc))
    } else {
        None
    }
}

fn find(grid: &[&[u8]], tile: u8) -> Vec<(usize, usize)> {
    let mut found = Vec::new();
    for (r, row) in grid.iter().enumerate() {
        for (c, &t) in row.iter().enumerate() {
            if t == tile {
                found.push((r, c));
            }
        }
    }

    found
}

fn bfs(grid: &[&[u8]], starts: &[(usize, usize)]) -> HashMap<(usize, usize), usize> {
    let mut dist: HashMap<(usize, usize), usize> = HashMap::new();
    let mut queue: VecDeque<(usize, usize)> = VecDeque::new();

    for &start in starts {
        dist.insert(start, 0);
        queue.push_back(start);
    }

    while let Some((r, c)) = queue.pop_front() {
        let d = dist[&(r, c)];
        for next in (0..4).filter_map(|dir| neighbor(grid, r, c, dir)) {
            if !dist.contains_key(&next) {
                dist.insert(next, d + 1);
                queue.push_back(next);
            }
        }
    }

    dist
}

fn min_moves(region: &str) -> usize {
    let grid: Vec<&[u8]> = region.lines().map(str::as_bytes).collect();
    let robots = find(&grid, b'@');
    let shelters = find(&grid, b'S');
    assert_eq!(
        robots.len(),
        shelters.len(),
        "expected one shelter per robot"
    );

    let dists: Vec<HashMap<(usize, usize), usize>> =
        robots.iter().map(|&robot| bfs(&grid, &[robot])).collect();

    // best[mask] = fewest moves to fill the shelters in `mask` (bit s = shelter s)
    // with the first `mask.count_ones()` robots.
    let n = shelters.len();
    let full = (1 << n) - 1;
    let mut best = vec![usize::MAX; full + 1];
    best[0] = 0;
    for mask in 0..full {
        if best[mask] == usize::MAX {
            continue;
        }

        let dist = &dists[mask.count_ones() as usize];
        for (s, shelter) in shelters.iter().enumerate() {
            if mask & (1 << s) != 0 {
                continue;
            }
            if let Some(&d) = dist.get(shelter) {
                let next = mask | (1 << s);
                best[next] = best[next].min(best[mask] + d);
            }
        }
    }

    assert!(best[full] < usize::MAX, "some robot can't reach a shelter");
    best[full]
}

fn part1(input: &str) -> String {
    input
        .trim()
        .split("\n\n")
        .map(min_moves)
        .product::<usize>()
        .to_string()
}

/// A* over the positions of all robots at once. Each robot is walled into its
/// own area, so robots only stop at walls, never at each other.
fn min_broadcast(region: &str) -> usize {
    let grid: Vec<&[u8]> = region.lines().map(str::as_bytes).collect();
    let to_shelter = bfs(&grid, &find(&grid, b'S'));

    // An instruction moves each robot at most one tile closer to a shelter, so
    // the robot furthest from one needs at least that many more instructions.
    let estimate =
        |robots: &[(usize, usize)]| robots.iter().map(|pos| to_shelter[pos]).max().unwrap();

    let start = find(&grid, b'@');
    let mut seen = HashSet::new();
    let mut queue = BinaryHeap::from([Reverse((estimate(&start), 0, start))]);

    while let Some(Reverse((_, moves, robots))) = queue.pop() {
        if estimate(&robots) == 0 {
            return moves;
        }
        if !seen.insert(robots.clone()) {
            continue;
        }

        for d in 0..4 {
            let next: Vec<(usize, usize)> = robots
                .iter()
                .map(|&(r, c)| neighbor(&grid, r, c, d).unwrap_or((r, c)))
                .collect();
            if !seen.contains(&next) {
                queue.push(Reverse((moves + 1 + estimate(&next), moves + 1, next)));
            }
        }
    }

    panic!("the robots can never all be on shelters at once");
}

fn part2(input: &str) -> String {
    input
        .trim()
        .split("\n\n")
        .map(min_broadcast)
        .product::<usize>()
        .to_string()
}

fn main() {
    let input = read_input(DAY);
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
";

    #[test]
    fn min_moves_example() {
        let moves: Vec<usize> = EXAMPLE.split("\n\n").map(min_moves).collect();
        assert_eq!(moves, [28, 36, 48]);
    }

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), "48384");
    }

    #[test]
    fn min_broadcast_example() {
        let moves: Vec<usize> = EXAMPLE.split("\n\n").map(min_broadcast).collect();
        assert_eq!(moves, [21, 16, 34]);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), "11424");
    }
}
