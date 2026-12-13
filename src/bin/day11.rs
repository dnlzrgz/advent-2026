use advent_2026::read_input;

const DAY: u8 = 11;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Op {
    Add(i64),
    SubFrom(i64),
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Cond {
    Always,
    Less(i64),
    Greater(i64),
}

fn parse(input: &str) -> Vec<(Op, Cond)> {
    input
        .lines()
        .map(|line| {
            let words: Vec<&str> = line.split_whitespace().collect();
            let (op, rest) = match words.as_slice() {
                ["acc", "=", "acc", "+", x, rest @ ..] => (Op::Add(x.parse().unwrap()), rest),
                ["acc", "=", x, "-", "acc", rest @ ..] => (Op::SubFrom(x.parse().unwrap()), rest),
                _ => panic!("unexpected instruction: {line}"),
            };
            let cond = match rest {
                [] => Cond::Always,
                ["if", "acc", "<", y] => Cond::Less(y.parse().unwrap()),
                ["if", "acc", ">", y] => Cond::Greater(y.parse().unwrap()),
                _ => panic!("unexpected condition: {line}"),
            };
            (op, cond)
        })
        .collect()
}

fn holds(cond: Cond, acc: i64) -> bool {
    match cond {
        Cond::Always => true,
        Cond::Less(y) => acc < y,
        Cond::Greater(y) => acc > y,
    }
}

fn apply(op: Op, acc: i64) -> i64 {
    match op {
        Op::Add(x) => acc + x,
        Op::SubFrom(x) => x - acc,
    }
}

fn run(program: &[(Op, Cond)], mut acc: i64) -> i64 {
    for &(op, cond) in program {
        if holds(cond, acc) {
            acc = apply(op, acc);
        }
    }

    acc
}

fn part1(input: &str) -> String {
    run(&parse(input), 2026).to_string()
}

/// The part of `lo..=hi` where `cond` is `want`, or `None` if there's none.
fn clip(cond: Cond, want: bool, (lo, hi): (i64, i64)) -> Option<(i64, i64)> {
    let (lo, hi) = match (cond, want) {
        (Cond::Always, true) => (lo, hi),
        (Cond::Always, false) => return None,
        (Cond::Less(y), true) => (lo, hi.min(y - 1)),
        (Cond::Less(y), false) => (lo.max(y), hi),
        (Cond::Greater(y), true) => (lo.max(y + 1), hi),
        (Cond::Greater(y), false) => (lo, hi.min(y)),
    };
    (lo <= hi).then_some((lo, hi))
}

/// The values that `op` turns into `lo..=hi`.
fn unapply(op: Op, (lo, hi): (i64, i64)) -> (i64, i64) {
    match op {
        Op::Add(x) => (lo - x, hi - x),
        Op::SubFrom(x) => (x - hi, x - lo),
    }
}

fn merge(mut ranges: Vec<(i64, i64)>) -> Vec<(i64, i64)> {
    ranges.sort();
    let mut merged: Vec<(i64, i64)> = Vec::new();
    for (lo, hi) in ranges {
        match merged.last_mut() {
            Some(last) if lo <= last.1 + 1 => last.1 = last.1.max(hi),
            _ => merged.push((lo, hi)),
        }
    }

    merged
}

/// Every starting value that makes `program` end at `target`, as ranges.
fn sources(program: &[(Op, Cond)], target: i64) -> Vec<(i64, i64)> {
    let mut ranges = vec![(target, target)];
    for &(op, cond) in program.iter().rev() {
        let mut before = Vec::new();
        for &range in &ranges {
            // The instruction ran: undo it, and the condition held.
            if let Some(r) = clip(cond, true, unapply(op, range)) {
                before.push(r);
            }
            // The instruction was skipped: acc didn't change, and the condition failed.
            if let Some(r) = clip(cond, false, range) {
                before.push(r);
            }
        }
        ranges = merge(before);
    }

    ranges
}

fn part2(input: &str) -> String {
    sources(&parse(input), 2026)
        .iter()
        .map(|&(lo, hi)| hi - lo + 1)
        .sum::<i64>()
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
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
";

    #[test]
    fn examples_from_statement() {
        let program = parse("acc = acc + -3\nacc = 93 - acc\n");
        assert_eq!(run(&program, 11), 85);

        let program = parse("acc = acc + 10 if acc < 100\n");
        assert_eq!(run(&program, 90), 100);
        assert_eq!(run(&program, 100), 100);
    }

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), "3545");
    }

    #[test]
    fn sources_example() {
        let ranges = sources(&parse(EXAMPLE), 2026);
        let ids: Vec<i64> = ranges.iter().flat_map(|&(lo, hi)| lo..=hi).collect();
        assert_eq!(ids.len(), 40);
        assert_eq!(ids[..5], [412, 415, 416, 421, 422]);
        assert_eq!(ids[35..], [497, 498, 503, 504, 507]);
        assert!(ids.iter().all(|&id| run(&parse(EXAMPLE), id) == 2026));
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), "40");
    }
}
