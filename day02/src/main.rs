#![feature(test)]

extern crate test;

fn main() {
    let input: &str = include_str!("input/input.txt");
    let part_one_solution = part_one(input);
    println!("part one solution: {part_one_solution}");

    let part_two_solution = part_two(input);
    println!("part two solution: {part_two_solution}");
}

fn get_num(c: char) -> usize {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("{c} is not a valid character")
    }
}

fn part_one(input: &str) -> usize {
    let mut position = 0;

    for c in input.trim().chars() {
        position += 1;

        // avoid underflow
        position += ((get_num(c) + 6) - (position % 6)) % 6
    }

    position
}

fn part_two(input: &str) -> usize {
    let mut chars = input.trim().chars().collect::<Vec<char>>();
    
    chars.sort_by_key(|&c| if c == 'r' { 0 } else { 6 - get_num(c) });

    let input = chars.iter().collect::<String>();

    part_one(input.as_str())
}

#[cfg(test)]
mod tests {
    use utils::tests::test_and_bench;

    test_and_bench!(
        part_one {
            given_p1_1 => 16,
            given_p1_2 => 11,
            given_p1_3 => 30,
            given_p1_4 => 35,
            input => 3564,
        }
    );

    test_and_bench!(
        part_two {
            given_p2_1 => 32,
            given_p2_2 => 33,
            given_p2_3 => 55,
            given_p2_4 => 103,
            input => 5713,
        }
    );
}
