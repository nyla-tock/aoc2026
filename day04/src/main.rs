#![feature(test)]

extern crate test;

use utils::parsing::parse_lines;

fn main() {
    let input: &str = include_str!("input/input.txt").trim();
    let part_one_solution = part_one(input);
    println!("part one solution: {part_one_solution}");

    let part_two_solution = part_two(input);
    println!("part two solution: {part_two_solution}");
}

fn parse_line(input: &str) -> usize {
    'outer: for size in 1..=input.len() {
        let mut label = vec!['?'; size];

        for (i, c) in input.chars().enumerate().filter(|(_, c)| *c != '?') {
            let label_pos = i % size;

            if label[label_pos] == '?' {
                label[label_pos] = c;
            } else if label[label_pos] != c {
                continue 'outer;
            }
        }

        return size;
    }

    panic!("No match found");
}

fn part_one(input: &str) -> usize {
    parse_lines::<String>(input)
        .iter()
        .map(|l| parse_line(l))
        .sum()
}

fn part_two(input: &str) -> usize {
    let input = parse_lines::<String>(input).join("");

    part_one(input.as_str())
}

#[cfg(test)]
mod tests {
    use utils::tests::test_and_bench;

    test_and_bench!(
        part_one {
            given_p1_1 => 3 + 2 + 5 + 4 + 1 + 1,
            constructed_p1_1 => 3,
            input => 7874,
        }
    );

    test_and_bench!(
        part_two {
            given_p2_1 => 16,
            input => 1772,
        }
    );
}
