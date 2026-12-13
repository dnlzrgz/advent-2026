use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};

use advent_2026::read_input;

const DAY: u8 = 12;

// Directions and doors: 0 = up, 1 = down, 2 = left, 3 = right
const DIRS: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

/// doors[from][to] = fewest steps from one middle door to another, u64::MAX if there's no way.
type Doors = [[u64; 4]; 4];

struct Room<'a> {
    template: Vec<&'a [u8]>,
    mundane: Vec<&'a [u8]>,
}

fn parse(input: &str) -> HashMap<u8, Room<'_>> {
    let mut rooms = HashMap::new();
    for chunk in input.split("Room \"").skip(1) {
        let (name, grids) = chunk.split_once("\":").unwrap();
        let mut grids = grids
            .trim()
            .split("\n\n")
            .map(|grid| grid.lines().map(str::as_bytes).collect());
        let room = Room {
            template: grids.next().unwrap(),
            mundane: grids.next().unwrap(),
        };
        rooms.insert(name.as_bytes()[0], room);
    }

    rooms
}

fn neighbor(n: usize, r: usize, c: usize, d: usize) -> Option<(usize, usize)> {
    let nr = r.checked_add_signed(DIRS[d].0)?;
    let nc = c.checked_add_signed(DIRS[d].1)?;
    (nr < n && nc < n).then_some((nr, nc))
}

/// Positions of the four middle doors of an n x n square, in door order.
fn door_cells(n: usize) -> [(usize, usize); 4] {
    let h = n / 2;
    [(0, h), (n - 1, h), (h, 0), (h, n - 1)]
}

fn mundane_doors(grid: &[&[u8]]) -> Doors {
    let n = grid.len();
    let cells = door_cells(n);
    let mut doors = [[u64::MAX; 4]; 4];

    for (from, &(r0, c0)) in cells.iter().enumerate() {
        let mut dist = vec![vec![u64::MAX; n]; n];
        dist[r0][c0] = 0;
        let mut queue = VecDeque::from([(r0, c0)]);
        while let Some((r, c)) = queue.pop_front() {
            for d in 0..4 {
                if let Some((nr, nc)) = neighbor(n, r, c, d)
                    && grid[nr][nc] == b'.'
                    && dist[nr][nc] == u64::MAX
                {
                    dist[nr][nc] = dist[r][c] + 1;
                    queue.push_back((nr, nc));
                }
            }
        }

        for (to, &(r, c)) in cells.iter().enumerate() {
            doors[from][to] = dist[r][c];
        }
    }

    doors
}

/// Door distances of a block laid out as `template`, where each cell is a
/// smaller block whose door distances are in `inner`.
///
/// Only middle doors matter: every other door on a block's edge is cut off
/// from its middle doors, so a path between middle doors never uses one.
fn block_doors(template: &[&[u8]], inner: &HashMap<u8, Doors>) -> Doors {
    let n = template.len();
    let cells = door_cells(n);
    let mut doors = [[u64::MAX; 4]; 4];

    for (from, &(r0, c0)) in cells.iter().enumerate() {
        // Dijkstra over (row, col, door) of the smaller blocks.
        let start = (r0, c0, from);
        let mut dist: HashMap<(usize, usize, usize), u64> = HashMap::from([(start, 0)]);
        let mut queue = BinaryHeap::from([Reverse((0, start))]);

        while let Some(Reverse((d, (r, c, door)))) = queue.pop() {
            if d > dist[&(r, c, door)] {
                continue;
            }

            let mut next = Vec::new();
            for (other, &steps) in inner[&template[r][c]][door].iter().enumerate() {
                if steps != u64::MAX {
                    next.push(((r, c, other), d + steps));
                }
            }
            // One step through the door lands on the facing door of the next block.
            if let Some((nr, nc)) = neighbor(n, r, c, door) {
                next.push(((nr, nc, door ^ 1), d + 1));
            }

            for (state, nd) in next {
                if dist.get(&state).is_none_or(|&old| nd < old) {
                    dist.insert(state, nd);
                    queue.push(Reverse((nd, state)));
                }
            }
        }

        for (to, &(r, c)) in cells.iter().enumerate() {
            if let Some(&d) = dist.get(&(r, c, to)) {
                doors[from][to] = d;
            }
        }
    }

    doors
}

fn fewest_steps(input: &str, expansions: u32) -> u64 {
    let rooms = parse(input);
    let mut doors: HashMap<u8, Doors> = rooms
        .iter()
        .map(|(&name, room)| (name, mundane_doors(&room.mundane)))
        .collect();

    // With no expansions the map is already T's template filled with mundane
    // rooms, so the templates are applied `expansions + 1` times.
    for _ in 0..=expansions {
        doors = rooms
            .iter()
            .map(|(&name, room)| (name, block_doors(&room.template, &doors)))
            .collect();
    }

    let steps = doors[&b'T'][2][3];
    assert!(steps < u64::MAX, "the right side can't be reached");
    steps
}

fn part1(input: &str) -> String {
    fewest_steps(input, 8).to_string()
}

fn part2(_input: &str) -> String {
    todo!();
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
Room \"T\":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room \"t\":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room \"9\":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room \"2\":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##
";

    #[test]
    fn mundane_doors_room_t() {
        let rooms = parse(EXAMPLE);
        let doors = mundane_doors(&rooms[&b'T'].mundane);
        assert_eq!(doors[2][3], 6); // left door to right door, around the middle wall
        assert_eq!(doors[3][2], 6);
    }

    #[test]
    fn no_expansions_example() {
        assert_eq!(fewest_steps(EXAMPLE, 0), 40);
    }

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), "19472200");
    }
}
