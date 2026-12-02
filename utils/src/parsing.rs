use std::str::FromStr;
use std::fmt::Debug;

pub fn parse_lines<T: FromStr>(input: &str) -> Vec<T>  where <T as FromStr>::Err: Debug {
    input.trim().lines().map(|n| n.trim().parse::<T>().unwrap()).collect()
}
