use std::collections::HashSet;

use advent_2026::read_input;

const DAY: u8 = 5;

#[derive(Debug, Clone, PartialEq)]
enum Button {
    Append(u64),
    Mul(u64),
    Div(u64),
    Replace(String, String),
    Oct,
    Bksp,
}

fn parse_button(s: &str) -> Button {
    let inner = s
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .unwrap_or_else(|| panic!("not a button: {s}"));

    if inner == "oct" {
        Button::Oct
    } else if inner == "bksp" {
        Button::Bksp
    } else if let Some(n) = inner.strip_prefix('*') {
        Button::Mul(n.parse().unwrap())
    } else if let Some(n) = inner.strip_prefix('/') {
        Button::Div(n.parse().unwrap())
    } else if let Some((a, b)) = inner.split_once("->") {
        Button::Replace(a.to_string(), b.to_string())
    } else {
        Button::Append(inner.parse().unwrap())
    }
}

fn parse_buttons(input: &str) -> Vec<Button> {
    input.split_whitespace().map(parse_button).collect()
}

fn press(button: &Button, value: u64) -> u64 {
    match button {
        Button::Append(a) => format!("{value}{a}").parse().unwrap(),
        Button::Mul(a) => value * a,
        Button::Div(a) => value / a,
        Button::Replace(from, to) => value.to_string().replace(from, to).parse().unwrap(),
        Button::Oct => format!("{value:o}").parse().unwrap(),
        Button::Bksp => value / 10,
    }
}

fn reachable(buttons: &[Button], presses: usize, max: u64) -> HashSet<u64> {
    let mut seen = HashSet::from([0]);
    let mut frontier = vec![0];

    for _ in 0..presses {
        if frontier.is_empty() {
            break;
        }

        let mut next = Vec::new();
        for &value in &frontier {
            for button in buttons {
                let new_value = press(button, value);
                if new_value <= max && seen.insert(new_value) {
                    next.push(new_value);
                }
            }
        }

        frontier = next;
    }

    seen
}

fn part1(input: &str) -> u64 {
    let buttons = parse_buttons(input);
    reachable(&buttons, 3, u64::MAX).iter().sum()
}

fn part2(input: &str) -> u64 {
    let buttons = parse_buttons(input);
    reachable(&buttons, usize::MAX, 9999).iter().sum()
}

fn main() {
    let input = read_input(DAY);
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_example_buttons() {
        assert_eq!(
            parse_buttons("[9] [*9] [/2] [1->9] [oct] [bksp]\n"),
            vec![
                Button::Append(9),
                Button::Mul(9),
                Button::Div(2),
                Button::Replace("1".to_string(), "9".to_string()),
                Button::Oct,
                Button::Bksp,
            ]
        );
    }

    #[test]
    fn press_examples_from_statement() {
        assert_eq!(press(&Button::Append(3), 0), 3);
        assert_eq!(press(&Button::Append(3), 3), 33);
        assert_eq!(press(&Button::Mul(11), 0), 0);
        assert_eq!(press(&Button::Mul(11), 123), 1353);
        assert_eq!(press(&Button::Div(7), 118), 16);
        assert_eq!(press(&Button::Div(7), 16), 2);
        let one_to_eight = Button::Replace("1".to_string(), "8".to_string());
        assert_eq!(press(&one_to_eight, 101), 808);
        let zero_to_eight = Button::Replace("0".to_string(), "8".to_string());
        assert_eq!(press(&zero_to_eight, 0), 8);
        assert_eq!(press(&Button::Oct, 123), 173);
        assert_eq!(press(&Button::Oct, 173), 255);
        assert_eq!(press(&Button::Bksp, 26), 2);
        assert_eq!(press(&Button::Bksp, 2), 0);
        assert_eq!(press(&Button::Bksp, 0), 0);
    }
}
