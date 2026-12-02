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

fn get_sorted(input: &str) -> Vec<(usize, usize)> {
    let nums = parse_lines::<usize>(input);

    let mut buckets = vec![0; *nums.iter().max().unwrap() + 1];

    for num in nums {
        buckets[num] += 1;
    }

    let mut output = buckets
        .into_iter()
        .enumerate()
        .filter(|p| p.1 != 0)
        .collect::<Vec<(usize, usize)>>();
    output.sort_by_key(|k| k.1);

    output
}

fn part_one(input: &str) -> usize {
    get_sorted(input)
        .into_iter()
        .rev()
        .take(3)
        .map(|p| p.0)
        .product()
}

fn part_two(input: &str) -> usize {
    get_sorted(input).into_iter().take(3).map(|p| p.0).product()
}

#[cfg(test)]
mod tests {
    use utils::tests::test_and_bench;

    test_and_bench!(
        part_one {
            given_p1_1 => 186276,
            input => 59343240,
        }
    );

    test_and_bench!(
        part_two {
            given_p1_1 => 193050,
            input => 305154080,
        }
    );
}
