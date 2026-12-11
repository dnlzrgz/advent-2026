use advent_2026::read_input;

const DAY: u8 = 8;

fn parse(input: &str) -> (Vec<u8>, usize, usize) {
    let mut values = input.lines().map(|line| line.split_once(": ").unwrap().1);
    let seed = values.next().unwrap().as_bytes().to_vec();
    let start: usize = values.next().unwrap().parse().unwrap();
    let length: usize = values.next().unwrap().parse().unwrap();
    (seed, start, length)
}

fn part1(input: &str) -> String {
    let (mut s, start, length) = parse(input);

    let mut n = 1;
    while s.len() < start - 1 + length {
        s.extend_from_within(n - 1..2 * n - 1);
        let len = s.len();
        s[len - n..].reverse();
        n += 1;
    }

    String::from_utf8(s[start - 1..start - 1 + length].to_vec()).unwrap()
}

fn before(seed_len: usize, k: usize) -> usize {
    seed_len + (k - 1) * k / 2
}

fn letter_at(seed: &[u8], mut p: usize) -> u8 {
    while p >= seed.len() {
        let mut k = (2 * (p - seed.len())).isqrt().max(1);
        while before(seed.len(), k + 1) <= p {
            k += 1;
        }
        while before(seed.len(), k) > p {
            k -= 1;
        }
        let j = p - before(seed.len(), k);
        p = 2 * k - 2 - j;
    }
    seed[p]
}

fn part2(input: &str) -> String {
    let (seed, start, length) = parse(input);
    let start = start + 100_000_000_000_000;

    (start - 1..start - 1 + length)
        .map(|p| letter_at(&seed, p) as char)
        .collect()
}

fn main() {
    let input = read_input(DAY);
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}
