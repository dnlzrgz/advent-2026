use advent_2026::read_input;

const DAY: u8 = 4;

fn works(barcode: &[u8], p: usize) -> bool {
    let mut instructions = vec![b'?'; p];
    for (i, &color) in barcode.iter().enumerate() {
        if color == b'?' {
            continue;
        }

        let slot = &mut instructions[i % p];
        if *slot == b'?' {
            *slot = color;
        } else if *slot != color {
            return false;
        }
    }

    true
}

fn min_instructions(barcode: &[u8]) -> usize {
    (1..=barcode.len())
        .find(|&p| works(barcode, p))
        .expect("p = barcode.len() always works")
}

fn part1(input: &str) -> u64 {
    input
        .lines()
        .map(|line| min_instructions(line.as_bytes()) as u64)
        .sum()
}

fn part2(input: &str) -> u64 {
    let barcode: String = input.lines().collect();
    min_instructions(barcode.as_bytes()) as u64
}

fn main() {
    let input = read_input(DAY);
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}
