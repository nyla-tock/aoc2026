use std::fmt::Debug;
use std::str::FromStr;

pub fn parse_lines<T: FromStr>(input: &str) -> Vec<T>
where
    <T as FromStr>::Err: Debug,
{
    input
        .trim()
        .lines()
        .map(|n| n.trim().parse::<T>().unwrap())
        .collect()
}

pub fn get_grid(input: &str) -> Vec<Vec<char>> {
    let grid: Vec<Vec<char>> = input.trim().lines().map(|l| l.chars().collect()).collect();

    if !grid.is_empty() && grid.iter().any(|v| v.len() != grid[0].len()) {
        panic!("Input is not a rectangle");
    }

    grid
}
