use advent_2026::read_input;

const DAY: u8 = 3;

fn part1(input: &str) -> u64 {
    let grid: Vec<&[u8]> = input.lines().map(|line| line.as_bytes()).collect();
    let rows = grid.len();
    let cols = grid[0].len();
    let mut count = 0;
    for r in 0..rows {
        for c in 0..cols {
            for d in 1..(rows - r).min(cols - c) {
                if grid[r][c] == b'#'
                    && grid[r + d][c] == b'#'
                    && grid[r][c + d] == b'#'
                    && grid[r + d][c + d] == b'#'
                {
                    count += 1;
                }
            }
        }
    }

    count
}

fn part2(input: &str) -> u64 {
    let grid: Vec<&[u8]> = input.lines().map(|line| line.as_bytes()).collect();
    let rows = grid.len() as i64;
    let cols = grid[0].len() as i64;
    let is_tree = |r: i64, c: i64| {
        (0..rows).contains(&r) && (0..cols).contains(&c) && grid[r as usize][c as usize] == b'#'
    };
    let mut count = 0;
    for r in 0..rows {
        for c in 0..cols {
            for dr in 0..rows {
                for dc in 1..cols {
                    if is_tree(r, c)
                        && is_tree(r + dr, c + dc)
                        && is_tree(r + dr + dc, c + dc - dr)
                        && is_tree(r + dc, c - dr)
                    {
                        count += 1;
                    }
                }
            }
        }
    }

    count
}

fn main() {
    let input = read_input(DAY);
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}
