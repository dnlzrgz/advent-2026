use std::collections::HashMap;

use advent_2026::read_input;

const DAY: u8 = 7;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Rule<'a> {
    At(i64, i64),
    Offset(i64, i64, &'a str),
    Between(&'a str, &'a str),
}

fn parse_pairs(s: &str) -> (i64, i64) {
    let (x, y) = s.split_once(',').unwrap();
    (x.parse().unwrap(), y.parse().unwrap())
}

fn parse(input: &str) -> HashMap<&str, Vec<Rule<'_>>> {
    let mut rules: HashMap<&str, Vec<Rule>> = HashMap::new();
    for line in input.lines() {
        let words: Vec<&str> = line.split_whitespace().collect();
        let (name, rule) = match words[..] {
            [name, "is", "at", pos] => {
                let (x, y) = parse_pairs(pos);
                (name, Rule::At(x, y))
            }
            [name, "is", delta, "from", base] => {
                let (dx, dy) = parse_pairs(delta);
                (name, Rule::Offset(dx, dy, base))
            }
            [name, "is", "between", a, "and", b] => (name, Rule::Between(a, b)),
            _ => panic!("unexpected line: {line}"),
        };
        rules.entry(name).or_default().push(rule);
    }

    rules
}

fn locate(rules: &HashMap<&str, Vec<Rule<'_>>>, name: &str) -> (i64, i64) {
    match rules[name][..] {
        [Rule::At(x, y)] => (x, y),
        [Rule::Offset(dx, dy, base)] => {
            let (x, y) = locate(rules, base);
            (x + dx, y + dy)
        }
        [Rule::Between(a, b)] => {
            let (ax, ay) = locate(rules, a);
            let (bx, by) = locate(rules, b);
            ((ax + bx) / 2, (ay + by) / 2)
        }
        _ => panic!("{name} has {} rules", rules[name].len()),
    }
}

fn part1(input: &str) -> String {
    let rules = parse(input);
    let (x, y) = locate(&rules, "SHOVEL");
    format!("{x},{y}")
}

fn number_names<'a>(rules: &HashMap<&'a str, Vec<Rule<'a>>>) -> HashMap<&'a str, usize> {
    let mut index: HashMap<&str, usize> = HashMap::new();
    let mut add = |name: &'a str| {
        let next = index.len();
        index.entry(name).or_insert(next);
    };

    for (&name, list) in rules {
        add(name);
        for rule in list {
            match *rule {
                Rule::At(_, _) => {}
                Rule::Offset(_, _, base) => add(base),
                Rule::Between(a, b) => {
                    add(a);
                    add(b);
                }
            }
        }
    }

    index
}

fn build_matrix(
    rules: &HashMap<&str, Vec<Rule<'_>>>,
    index: &HashMap<&str, usize>,
) -> Vec<Vec<f64>> {
    let n = index.len();
    let mut matrix = Vec::new();

    for (&name, list) in rules {
        for rule in list {
            let mut row = vec![0.0; n + 2];
            match *rule {
                Rule::At(x, y) => {
                    row[index[name]] += 1.0;
                    row[n] = x as f64;
                    row[n + 1] = y as f64;
                }
                Rule::Offset(dx, dy, base) => {
                    row[index[name]] += 1.0;
                    row[index[base]] -= 1.0;
                    row[n] = dx as f64;
                    row[n + 1] = dy as f64;
                }
                Rule::Between(a, b) => {
                    row[index[name]] += 2.0;
                    row[index[a]] -= 1.0;
                    row[index[b]] -= 1.0;
                }
            }
            matrix.push(row);
        }
    }

    matrix
}

const EPS: f64 = 1e-9;

fn eliminate(matrix: &mut [Vec<f64>], n: usize) {
    let mut row = 0;
    for col in 0..n {
        if row == matrix.len() {
            break;
        }

        let best = (row..matrix.len())
            .max_by(|&a, &b| matrix[a][col].abs().total_cmp(&matrix[b][col].abs()))
            .unwrap();
        if matrix[best][col].abs() < EPS {
            continue;
        }
        matrix.swap(row, best);

        let pivot = matrix[row][col];
        for v in matrix[row].iter_mut() {
            *v /= pivot;
        }

        let pivot_row = matrix[row].clone();
        for (r, other) in matrix.iter_mut().enumerate() {
            let factor = other[col];
            if r != row && factor.abs() > EPS {
                for (v, p) in other.iter_mut().zip(&pivot_row) {
                    *v -= factor * p;
                }
            }
        }

        row += 1;
    }
}

fn solve(input: &str, target: &str) -> String {
    let rules = parse(input);
    let index = number_names(&rules);
    let n = index.len();
    let mut matrix = build_matrix(&rules, &index);
    eliminate(&mut matrix, n);

    let t = index[target];
    let row = matrix
        .iter()
        .find(|r| (r[t] - 1.0).abs() < EPS)
        .unwrap_or_else(|| panic!("{target} is not pinned down"));
    let pinned = row[..n]
        .iter()
        .enumerate()
        .all(|(c, v)| c == t || v.abs() < EPS);
    assert!(pinned, "{target} depends on unknown locations");

    let (x, y) = (row[n].round(), row[n + 1].round());
    assert!(
        (row[n] - x).abs() < 1e-6 && (row[n + 1] - y).abs() < 1e-6,
        "{target} is not on whole numbers"
    );
    format!("{},{}", x as i64, y as i64)
}

fn part2(input: &str) -> String {
    solve(input, "X")
}

fn main() {
    let input = read_input(DAY);
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}
