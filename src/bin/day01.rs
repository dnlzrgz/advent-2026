use std::collections::HashMap;

use advent_2026::read_input;

const DAY: u8 = 1;

fn sorted_by_count(input: &str) -> Vec<(u64, usize)> {
    let mut counts = HashMap::new();
    for line in input.lines() {
        let id: u64 = line.parse().unwrap();
        *counts.entry(id).or_insert(0) += 1;
    }

    let mut by_count: Vec<_> = counts.into_iter().collect();
    by_count.sort_by_key(|&(id, n)| (n, id));
    by_count
}

fn part1(input: &str) -> u64 {
    sorted_by_count(input)
        .iter()
        .rev()
        .take(3)
        .map(|&(id, _)| id)
        .product()
}

fn part2(input: &str) -> u64 {
    sorted_by_count(input)
        .iter()
        .take(3)
        .map(|&(id, _)| id)
        .product()
}

fn main() {
    let input = read_input(DAY);
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}
