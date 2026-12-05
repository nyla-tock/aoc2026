#![feature(test)]

extern crate test;

use itertools::Itertools; // for .unique()

fn main() {
    let input: &str = include_str!("input/input.txt").trim();
    let part_one_solution = part_one(input);
    println!("part one solution: {part_one_solution}");

    let part_two_solution = part_two(input);
    println!("part two solution: {part_two_solution}");
}

enum Button {
    Num(usize),
    Mul(usize),
    Div(usize),
    Sub(usize, usize), // substitution, not subtraction
    Oct,
    Bksp,
}

fn digit(b: u8) -> usize {
    (b - b'0') as usize
}

impl Button {
    fn from(s: &str) -> Self {
        match s
            .strip_prefix("[")
            .and_then(|t| t.strip_suffix("]"))
            .unwrap()
            .as_bytes()
        {
            [a] => Button::Num(digit(*a)),
            [b'*', a] => Button::Mul(digit(*a)),
            [b'/', a] => Button::Div(digit(*a)),
            [a, b'-', b'>', b] => Button::Sub(digit(*a), digit(*b)),
            b"oct" => Button::Oct,
            b"bksp" => Button::Bksp,
            _ => panic!(),
        }
    }

    fn apply_to(&self, num: usize) -> usize {
        match self {
            Button::Num(a) => num * 10 + a,
            Button::Mul(a) => num * a,
            Button::Div(a) => num / a,
            Button::Sub(a, b) => num
                .to_string()
                .replace(a.to_string().as_str(), b.to_string().as_str())
                .parse()
                .unwrap(),
            Button::Oct => format!("{:o}", num).parse().unwrap(),
            Button::Bksp => num / 10,
        }
    }
}

fn parse_input(input: &str) -> Vec<Button> {
    input.split(" ").map(Button::from).collect()
}

fn part_one(input: &str) -> usize {
    let buttons = parse_input(input);
    let mut reached = vec![0];

    for _ in 0..3 {
        let mut newly_reached: Vec<usize> = Vec::new();

        for num in reached.iter() {
            for button in buttons.iter() {
                newly_reached.push(button.apply_to(*num));
            }
        }

        reached.extend(newly_reached);
        reached = reached.into_iter().unique().collect();
    }

    reached.iter().sum()
}

fn part_two(input: &str) -> usize {
    let buttons = parse_input(input);
    let mut reached = vec![0];

    let mut reached_size = 1;

    loop {
        let mut newly_reached: Vec<usize> = Vec::new();

        for num in reached.iter() {
            for button in buttons.iter() {
                let new_num = button.apply_to(*num);
                if new_num < 10000 {
                    newly_reached.push(button.apply_to(*num));
                }
            }
        }

        reached.extend(newly_reached);
        reached = reached.into_iter().unique().collect();

        if reached_size == reached.len() {
            break;
        }

        reached_size = reached.len();
    }

    reached.iter().sum()
}

#[cfg(test)]
mod tests {
    use utils::tests::test_and_bench;

    test_and_bench!(
        part_one {
            given_p1_1 => 4268,
            input => 21665,
        }
    );

    test_and_bench!(
        part_two {
            given_p1_1 => 35332647,
            input => 40020712,
        }
    );
}
