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
