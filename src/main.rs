#![feature(portable_simd)]

use std::{collections::HashMap, simd::Simd, thread};
mod boilerplate;
use boilerplate::*;

fn main() {
    clear_screen();

    let count = 65000;
    let mut strategies = HashMap::new();

    Strategy::new_into(&mut strategies, "Normal", &count_normal);
    Strategy::new_into(&mut strategies, "Simd  ", &count_simd);
    Strategy::new_into(&mut strategies, "Thread", &count_thread);

    for strategy in strategies.values_mut() {
        // Time each function
        strategy.update(count);
        // Print each result
        strategy.print();
    }
}

fn count_normal(num: u16) {
    for i in 0..num {
        let _output = i + 10;
    }
}

#[allow(dead_code)]
fn count_simd(num: u16) {
    // Math to setup the calculations
    const LENGTH: u16 = VecType::LEN as u16;
    let max = num / LENGTH;

    // construct a 0-15 array to make it accurate
    let mut nums = [0 as u16; LENGTH as usize];
    for (i, v) in nums.iter_mut().enumerate() {
        *v = i as u16;
    }
    let consecutive_offsets = Simd::from(nums);
    let lots_of_10s: VecType = Simd::splat(10);

    for i in 0..max as u16 {
        let lots_of_lowest_number: VecType = Simd::splat(i * LENGTH);
        // 0, 0, 0, 0
        let intermediate = lots_of_lowest_number + consecutive_offsets;
        // 0, 1, 2, 3
        let _output = intermediate + lots_of_10s;
        // 10, 11, 12, 13
    }
}

#[allow(dead_code)]
fn count_thread(num: u16) {
    // Math to setup calcuations
    let thread_count = 20;
    let size = num / thread_count;
    let mut threads = Vec::new();

    for i in 0..thread_count {
        let start = i * size;
        let end = start + size;
        threads.push(thread::spawn(move || {
            for i in start..end {
                let _output = i + 10;
            }
        }));
    }

    // Wait for all threads to finish
    for thread in threads {
        let _output = thread.join();
    }
}
