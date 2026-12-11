use advent_2026::read_input;

const DAY: u8 = 9;

// Directions: 0 = up, 1 = down, 2 = left, 3 = right
const DIRS: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

type Edges = Vec<Vec<[Option<bool>; 4]>>;

fn opposite(d: usize) -> usize {
    d ^ 1
}

fn connections(tile: u8) -> Option<[bool; 4]> {
    match tile {
        b'|' => Some([true, true, false, false]),
        b'-' => Some([false, false, true, true]),
        b'F' => Some([false, true, false, true]),
        b'7' => Some([false, true, true, false]),
        b'L' => Some([true, false, false, true]),
        b'J' => Some([true, false, true, false]),
        _ => None, // '.' and '#'
    }
}

fn neighbor(grid: &[&[u8]], r: usize, c: usize, d: usize) -> Option<(usize, usize)> {
    let nr = r.checked_add_signed(DIRS[d].0)?;
    let nc = c.checked_add_signed(DIRS[d].1)?;
    if nr < grid.len() && nc < grid[0].len() && grid[nr][nc] != b'#' {
        Some((nr, nc))
    } else {
        None
    }
}

fn set(edges: &mut Edges, grid: &[&[u8]], r: usize, c: usize, d: usize, on: bool) {
    edges[r][c][d] = Some(on);
    if let Some((nr, nc)) = neighbor(grid, r, c, d) {
        edges[nr][nc][opposite(d)] = Some(on);
    }
}

fn parse(input: &str) -> (Vec<&[u8]>, Edges) {
    let grid: Vec<&[u8]> = input.lines().map(str::as_bytes).collect();
    let mut edges = vec![vec![[None; 4]; grid[0].len()]; grid.len()];
    for r in 0..grid.len() {
        for c in 0..grid[0].len() {
            if grid[r][c] == b'#' {
                continue;
            }
            for d in 0..4 {
                if neighbor(&grid, r, c, d).is_none() {
                    set(&mut edges, &grid, r, c, d, false);
                }
            }
            if let Some(conn) = connections(grid[r][c]) {
                for (d, &on) in conn.iter().enumerate() {
                    set(&mut edges, &grid, r, c, d, on);
                }
            }
        }
    }

    (grid, edges)
}

fn propagate(grid: &[&[u8]], edges: &mut Edges) {
    let mut changed = true;
    while changed {
        changed = false;
        for r in 0..grid.len() {
            for c in 0..grid[0].len() {
                if grid[r][c] == b'#' {
                    continue;
                }
                let links = edges[r][c];
                let on = links.iter().filter(|&&l| l == Some(true)).count();
                let unknown = links.iter().filter(|l| l.is_none()).count();
                if unknown == 0 {
                    continue;
                }
                let fill = if on == 2 {
                    false
                } else if on + unknown == 2 {
                    true
                } else {
                    continue;
                };
                for (d, link) in links.iter().enumerate() {
                    if link.is_none() {
                        set(edges, grid, r, c, d, fill);
                    }
                }
                changed = true;
            }
        }
    }
}

const COSTS: [(u8, u64); 6] = [
    (b'|', 2),
    (b'-', 3),
    (b'F', 5),
    (b'7', 7),
    (b'L', 11),
    (b'J', 13),
];

/// Turns off every unknown link that would close a loop smaller than the
/// whole board. Returns whether anything changed.
fn forbid_small_loops(grid: &[&[u8]], edges: &mut Edges) -> bool {
    let tiles = grid
        .iter()
        .flat_map(|row| row.iter())
        .filter(|&&t| t != b'#')
        .count();
    let mut changed = false;
    for r in 0..grid.len() {
        for c in 0..grid[0].len() {
            // A chain end has exactly one link on ('#' tiles have none).
            if edges[r][c].iter().filter(|&&l| l == Some(true)).count() != 1 {
                continue;
            }

            // Walk the chain to its other end, counting its tiles.
            let (mut er, mut ec) = (r, c);
            let mut came_from = None;
            let mut len = 1;
            while let Some(d) =
                (0..4).find(|&d| Some(d) != came_from && edges[er][ec][d] == Some(true))
            {
                (er, ec) = neighbor(grid, er, ec, d).expect("an on link leads to a tile");
                came_from = Some(opposite(d));
                len += 1;
            }

            if len == tiles {
                continue; // closing this chain would be the final loop
            }

            for d in 0..4 {
                if neighbor(grid, r, c, d) == Some((er, ec)) && edges[r][c][d].is_none() {
                    set(edges, grid, r, c, d, false);
                    changed = true;
                }
            }
        }
    }

    changed
}

fn score(grid: &[&[u8]], edges: &Edges) -> u64 {
    let mut total: u64 = 0;
    for (r, row) in edges.iter().enumerate() {
        for (c, links) in row.iter().enumerate() {
            if grid[r][c] == b'#' || links.contains(&None) {
                continue;
            }

            let shape = links.map(|l| l == Some(true));
            let (_, cost) = COSTS
                .iter()
                .find(|&&(tile, _)| connections(tile) == Some(shape))
                .expect("a fully known trace has exactly two links");
            total += cost * (1 + r as u64 + 1000 * c as u64);
        }
    }

    total
}

fn part1(input: &str) -> String {
    let (grid, mut edges) = parse(input);
    propagate(&grid, &mut edges);
    score(&grid, &edges).to_string()
}

fn part2(input: &str) -> String {
    let (grid, mut edges) = parse(input);
    loop {
        propagate(&grid, &mut edges);
        if !forbid_small_loops(&grid, &mut edges) {
            break;
        }
    }
    let solved = grid.iter().zip(&edges).all(|(row, links)| {
        row.iter()
            .zip(links)
            .all(|(&t, l)| t == b'#' || !l.contains(&None))
    });
    assert!(solved, "deduction stalled: some traces are still unknown");
    score(&grid, &edges).to_string()
}

fn main() {
    let input = read_input(DAY);
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}
