#![feature(test)]

extern crate test;

fn main() {
    let input: &str = include_str!("input/input.txt").trim();
    let part_one_solution = part_one(input);
    println!("part one solution: {part_one_solution}");

    let part_two_solution = part_two(input);
    println!("part two solution: {part_two_solution}");
}

fn part_one(input: &str) -> usize {
    0
}

fn part_two(input: &str) -> usize {
    0
}

#[cfg(test)]
mod tests {
    use utils::tests::test_and_bench;

    test_and_bench!(
        part_one {
            given_p1_1 => 0,
            // input => 0,
        }
    );

    test_and_bench!(
        part_two {
            given_p1_1 => 0,
            // input => 0,
        }
    );
}
