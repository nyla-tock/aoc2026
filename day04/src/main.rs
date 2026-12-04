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

fn part_one(input: &str) -> usize {
    let input = parse_lines::<String>(input);

    let mut works_total = 0;

    for line in input {
        for size in 1..=line.len() {
            let mut label = vec!['?'; size];

            let mut works = true;
            for (i, c) in line.chars().enumerate() {
                if c == '?' {
                    continue;
                }

                let label_pos = i % size;

                if label[label_pos] == '?' {
                    label[label_pos] = c;
                    continue;
                }

                if label[label_pos] != c {
                    works = false;
                    break;
                }
            }

            if works {
                works_total += size;
                break;
            }
        }
    }

    works_total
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
