#[allow(unused_imports)]
use crate::utils::prelude::*;

pub fn run(_input: &str) -> u64 {
    let mut result = 0_usize;

    for line in _input.lines() {
        let data = line.split_once(":").unwrap();
        // println!("{:?}", data);
        
        let (key, values): (u64, Vec<u32>) = (
            data.0.trim().parse().unwrap(),
            data.1.split_whitespace().map(|s| s.parse().unwrap()).collect()
        );

        // println!("{}", key);

        for i in 0..2u32.pow(values.len() as u32 - 1) {
            let mut eval = values[0];

            for j in 1..values.len() {
                let operation = i % 2u32.pow(j as u32) < 2u32.pow(j as u32 - 1);
                // println!("\t\t{}", operation);

                if operation {
                    eval += values[j];
                } else {
                    eval *= values[j];
                }
            }

            // println!("\t{}", eval);

            if key == eval as u64 {
                result += key as usize;
                break;
            }
        }
    }

    result.try_into().unwrap()
}