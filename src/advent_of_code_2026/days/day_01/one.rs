#[allow(unused_imports)]
use crate::utils::prelude::*;

pub fn run(input: &str) -> u64 {
    let bytes = input.as_bytes();
    let mut counts = [0u16; 1000];

    for chunk in bytes.chunks(5) {
        let id = (chunk[0] - b'0') as usize * 100
               + (chunk[1] - b'0') as usize * 10
               + (chunk[2] - b'0') as usize;

        counts[id] += 1;
    }

    let mut a = (0u16, 0u64);
    let mut b = (0u16, 0u64);
    let mut c = (0u16, 0u64);

    for (id, &n) in counts.iter().enumerate() {
        if n > c.0 {
            let entry = (n, id as u64);

            if n > a.0 {
                c = b;
                b = a;
                a = entry;
            } else if n > b.0 {
                c = b;
                b = entry;
            } else {
                c = entry;
            }
        }
    }

    a.1 * b.1 * c.1
}