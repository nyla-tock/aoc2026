#![feature(test)]

extern crate test;

use regex::Regex;
use std::collections::{HashMap, HashSet};

// Sparse matrix stuff is from a different project
// It's all written by me, but was written well before advent of code
use utils::field::Field;
use utils::matrix::Matrix;
use utils::parsing::parse_lines;
use utils::rational::Rational;
use utils::sparse_matrix::SparseMatrix;

fn main() {
    let input: &str = include_str!("input/input.txt").trim();
    let part_one_solution = part_one(input);
    println!(
        "part one solution: {},{}",
        part_one_solution.0, part_one_solution.1
    );

    let part_two_solution = part_two(input);
    println!(
        "part two solution: {},{}",
        part_two_solution.0, part_two_solution.1
    );
}

#[derive(Debug)]
enum Location {
    At {
        label: String,
        pos: (i64, i64),
    },
    Relative {
        label: String,
        from: String,
        relative_pos: (i64, i64),
    },
    Between {
        label: String,
        between1: String,
        between2: String,
    },
}

impl Location {
    fn from_line(line: &str) -> Self {
        let at_matcher = Regex::new(r"(?<label>\w+) is at (?<x>\d+),(?<y>\d+)").unwrap();
        let relative_matcher =
            Regex::new(r"(?<label>\w+) is (?<x>[+-]\d+),(?<y>[+-]\d+) from (?<from>\w+)").unwrap();
        let between_matcher =
            Regex::new(r"(?<label>\w+) is between (?<b1>\w+) and (?<b2>\w+)").unwrap();

        if let Some(caps) = at_matcher.captures(line) {
            return Self::At {
                label: caps["label"].to_string(),
                pos: (caps["x"].parse().unwrap(), caps["y"].parse().unwrap()),
            };
        }

        if let Some(caps) = relative_matcher.captures(line) {
            return Self::Relative {
                label: caps["label"].to_string(),
                from: caps["from"].to_string(),
                relative_pos: (caps["x"].parse().unwrap(), caps["y"].parse().unwrap()),
            };
        }

        if let Some(caps) = between_matcher.captures(line) {
            return Self::Between {
                label: caps["label"].to_string(),
                between1: caps["b1"].to_string(),
                between2: caps["b2"].to_string(),
            };
        }

        panic!("Line does not match pattern");
    }
}

fn parse_input(input: &str) -> Vec<Location> {
    parse_lines::<String>(input)
        .iter()
        .map(|s| Location::from_line(s.as_str()))
        .collect()
}

fn get_unique_labels(locations: &Vec<Location>) -> Vec<String> {
    let mut output = HashSet::new();

    for location in locations {
        match location {
            Location::At { label: l, .. } => {
                output.insert(l);
            }
            Location::Relative {
                label: l, from: f, ..
            } => {
                output.insert(l);
                output.insert(f);
            }
            Location::Between {
                label: l,
                between1: b1,
                between2: b2,
            } => {
                output.insert(l);
                output.insert(b1);
                output.insert(b2);
            }
        }
    }

    output.into_iter().cloned().collect()
}

fn solve_locations(locations: Vec<Location>) -> HashMap<String, (usize, usize)> {
    let unique_labels = get_unique_labels(&locations);

    let mut label_index = HashMap::new();
    for (i, label) in unique_labels.iter().enumerate() {
        label_index.insert(label, i * 2);
    }
    let label_index = label_index;

    let matrix_shape = (locations.len() * 2, unique_labels.len() * 2 + 1);

    let last_col = matrix_shape.1 - 1;
    let mut matrix: SparseMatrix<Rational> = Matrix::new(matrix_shape.0, matrix_shape.1);

    for (i, location) in locations.iter().enumerate() {
        match location {
            Location::At {
                label: l,
                pos: (x, y),
            } => {
                let col = *label_index.get(l).unwrap();

                matrix.set(i * 2, col, Rational::new(1, 1));
                matrix.set(i * 2, last_col, Rational::new(*x, 1));
                matrix.set(i * 2 + 1, col + 1, Rational::new(1, 1));
                matrix.set(i * 2 + 1, last_col, Rational::new(*y, 1));
            }
            Location::Relative {
                label: l,
                from: f,
                relative_pos: (x, y),
            } => {
                let col = *label_index.get(l).unwrap();
                let from_col = *label_index.get(f).unwrap();

                matrix.set(i * 2, col, Rational::new(1, 1));
                matrix.set(i * 2, from_col, Rational::new(-1, 1));
                matrix.set(i * 2, last_col, Rational::new(*x, 1));
                matrix.set(i * 2 + 1, col + 1, Rational::new(1, 1));
                matrix.set(i * 2 + 1, from_col + 1, Rational::new(-1, 1));
                matrix.set(i * 2 + 1, last_col, Rational::new(*y, 1));
            }
            Location::Between {
                label: l,
                between1: b1,
                between2: b2,
            } => {
                let col = *label_index.get(l).unwrap();
                let b1_col = *label_index.get(b1).unwrap();
                let b2_col = *label_index.get(b2).unwrap();

                matrix.set(i * 2, col, Rational::new(1, 1));
                matrix.set(i * 2, b1_col, Rational::new(-1, 2));
                matrix.set(i * 2, b2_col, Rational::new(-1, 2));

                matrix.set(i * 2 + 1, col + 1, Rational::new(1, 1));
                matrix.set(i * 2 + 1, b1_col + 1, Rational::new(-1, 2));
                matrix.set(i * 2 + 1, b2_col + 1, Rational::new(-1, 2));
            }
        }
    }

    let solved = matrix.rref();

    let mut output = HashMap::new();
    let mut row_idx = 0;
    let mut col_idx = 0;
    while row_idx < matrix_shape.0 {
        while solved.get(row_idx, col_idx).is_negligible() {
            col_idx += 1;
        }

        let label = unique_labels[col_idx / 2].clone();

        output.insert(
            label,
            (
                solved.get(row_idx, matrix_shape.1 - 1).get_numerator() as usize,
                solved.get(row_idx + 1, matrix_shape.1 - 1).get_numerator() as usize,
            ),
        );

        row_idx += 2;
    }

    output
}

fn part_one(input: &str) -> (usize, usize) {
    let locations = parse_input(input);
    let solved_locations = solve_locations(locations);

    *solved_locations.get("SHOVEL").unwrap()
}

fn part_two(input: &str) -> (usize, usize) {
    let locations = parse_input(input);
    let solved_locations = solve_locations(locations);

    *solved_locations.get("X").unwrap()
}

#[cfg(test)]
mod tests {
    use utils::tests::test_and_bench;

    test_and_bench!(
        part_one {
            given_p1_1 => (10185, 13797),
            input => (16928, 11365),
        }
    );

    test_and_bench!(part_two {
        input => (18939, 17049),
    });
}
