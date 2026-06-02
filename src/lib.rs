use std::fs::File;
use std::io::{BufRead, BufReader};

use rayon::prelude::*;

pub type Bitmap = u128;

pub fn convert_tickets_to_bitmap(path: &str) -> Vec<Bitmap> {
    let file = File::open(path).expect("Failed to open file");
    let reader = BufReader::new(file);
    let mut bitmaps = Vec::new();
    for line in reader.lines() {
        if let Ok(l) = line {
            let nums: Vec<u32> = l.split_whitespace().filter_map(|s| s.parse().ok()).collect();
            let bitmap = nums_to_bitmap(&nums);
            bitmaps.push(bitmap);
        }
    }
    bitmaps
}

pub fn nums_to_bitmap(nums: &[u32]) -> u128 {
    nums.iter().fold(0u128, |acc, &n| acc | (1u128 << n))
}

pub fn match_count(ticket: u128, winning: u128) -> u32 {
    (ticket & winning).count_ones()
}

pub fn count_match_frequencies(tickets: &[u128], winning: u128) -> [usize; 4] {
    tickets.par_iter().map(|&t| match match_count(t, winning) {
        2 => [1, 0, 0, 0],
        3 => [0, 1, 0, 0],
        4 => [0, 0, 1, 0],
        5 => [0, 0, 0, 1],
        _ => [0, 0, 0, 0],
    }).reduce(|| [0; 4], |a, b| [a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]])
}