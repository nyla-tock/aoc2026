#![feature(test)]

extern crate test;

fn main() {
    let input: &str = include_str!("input/input.txt").trim();
    let part_one_solution = part_one(input);
    println!("part one solution: {part_one_solution}");

    let part_two_solution = part_two(input);
    println!("part two solution: {part_two_solution}");
}

fn parse_input(input: &str) -> (String, usize, usize) {
    let lines = input.lines().collect::<Vec<&str>>();

    let seed = lines[0].split(": ").nth(1).unwrap().to_owned();
    let start = lines[1].split(": ").nth(1).unwrap().parse().unwrap();
    let length = lines[2].split(": ").nth(1).unwrap().parse().unwrap();

    (seed, start, length)
}

fn part_one(input: &str) -> String {
    let (seed, start, length) = parse_input(input);

    iterative(seed, start, length)
}

fn iterative(seed: String, start: usize, length: usize) -> String {
    let mut working = seed;
    let mut n = 1;

    while working.len() < start + length {
        working += working[(n - 1)..(2 * n - 1)]
            .chars()
            .rev()
            .collect::<String>()
            .as_str();
        n += 1;
    }

    working[(start - 1)..(start + length - 1)].to_owned()
}

fn part_two(input: &str) -> String {
    let (seed, start, length) = parse_input(input);
    recurse(seed, start + 100000000000000, length)
}

fn recurse(seed: String, start: usize, length: usize) -> String {
    if start < 1000 {
        return iterative(seed, start, length);
    }

    let n = (start - seed.len()) as f64;
    let n = ((n * 8.0 + 1.0).sqrt() - 1.0) / 2.0;

    let mut n = n as usize;
    if n * (n + 1) / 2 < start - seed.len() {
        n += 1;
    }
    let n = n;

    let section_start_dist = start - seed.len() - (n - 1) * n / 2;

    if section_start_dist + length > n + 1 {
        panic!("crosses section boundary");
    }

    let next_start = 2 * n - section_start_dist - length + 1;
    recurse(seed, next_start, length).chars().rev().collect()
}

#[cfg(test)]
mod tests {
    use utils::tests::test_and_bench;

    test_and_bench!(
        part_one {
            given_p1_1 => "dceacbed",
            input => "fhdfgshdrwgshqhd",
        }
    );

    test_and_bench!(
        part_two {
            given_p1_1 => "edebcaac",
            input => "frwhsgfdqfrwgsdh",
        }
    );
}
