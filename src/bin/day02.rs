use advent_2026::read_input;

const DAY: u8 = 2;

fn part1(input: &str) -> u64 {
    let mut waypoints = "roygbv".chars().cycle().skip(1);
    input
        .trim()
        .chars()
        .map(|next_waypoint| {
            assert!(
                "roygbv".contains(next_waypoint),
                "unknown color {next_waypoint:?}"
            );
            let skipped = waypoints
                .position(|waypoint| waypoint == next_waypoint)
                .unwrap();

            skipped as u64 + 1
        })
        .sum()
}

const COLORS: &str = "roygbv";

fn dist(current: usize, target: usize) -> u64 {
    (target as i64 - current as i64 - 1).rem_euclid(6) as u64 + 1
}

fn part2(input: &str) -> u64 {
    let mut counts = [0usize; 6];
    for next_waypoint in input.trim().chars() {
        let index = COLORS.find(next_waypoint).expect("unknown color");
        counts[index] += 1;
    }

    let mut current = 0; // the robot starts on red
    let mut moves = 0;
    while let Some(target) = (0..6)
        .filter(|&color| counts[color] > 0)
        .max_by_key(|&color| dist(current, color))
    {
        counts[target] -= 1;
        moves += dist(current, target);
        current = target;
    }

    moves
}

fn main() {
    let input = read_input(DAY);
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}
