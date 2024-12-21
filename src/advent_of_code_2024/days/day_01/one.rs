#[allow(unused_imports)]
use crate::utils::prelude::*;

pub fn run(_input: &str) -> u64 {
    let mut pairs: Vec<(i32, i32)> = _input
        .lines()
        .map(|line| {
            let mut nums = line.split_whitespace().map(|num| num.parse::<i32>().unwrap());
            (nums.next().unwrap(), nums.next().unwrap())
        })
        .collect();

    pairs.sort_unstable_by_key(|&(left, _)| left);
    let left_list: Vec<_> = pairs.iter().map(|&(left, _)| left).collect();
    pairs.sort_unstable_by_key(|&(_, right)| right);
    let right_list: Vec<_> = pairs.iter().map(|&(_, right)| right).collect();

    left_list
        .iter()
        .zip(right_list.iter())
        .map(|(left, right)| (left - right).abs())
        .sum::<i32>() as u64
}