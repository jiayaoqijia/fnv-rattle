// Copyright 2026 The fnv-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times hashes and maps. This file also compiles against the Rust crate `fnv`, with which it compares: see README.md.

use fnv::{FnvHashMap, FnvHasher};
use std::collections::HashMap;
use std::hash::Hasher;
use std::hint::black_box;
use std::time::Instant;

fn numbers(count: usize) -> Vec<u64> {
    let mut out: Vec<u64> = Vec::new();
    let mut state: u64 = 20261220;
    for _ in 0..count {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        out.push(state ^ state >> 32);
    }
    out
}

fn line(name: &str, best: u64, rounds: u64) {
    let hundredths = best * 100 / rounds;
    println!("{:<34} {:>8}.{:02} ns", name, hundredths / 100, hundredths % 100);
}

// The best of 9 runs.
fn bytes(name: &str, len: usize, rounds: usize) {
    let mut data: Vec<u8> = Vec::new();
    for number in numbers(len) {
        data.push(number as u8);
    }
    let mut best = u64::MAX;
    for _ in 0..9 {
        let mut sum: u64 = 0;
        let start = Instant::now();
        for _ in 0..rounds {
            let mut hasher = FnvHasher::default();
            hasher.write(black_box(&data));
            sum = sum.wrapping_add(hasher.finish());
        }
        let nanos = start.elapsed().as_nanos() as u64;
        black_box(sum);
        best = best.min(nanos);
    }
    line(name, best, rounds as u64);
}

fn integers(rounds: usize) {
    let keys = numbers(1024);
    let mut best32 = u64::MAX;
    let mut best64 = u64::MAX;
    for _ in 0..9 {
        let mut sum: u64 = 0;
        let start = Instant::now();
        for _ in 0..rounds {
            for &key in black_box(&keys) {
                let mut hasher = FnvHasher::default();
                hasher.write_u32(key as u32);
                sum = sum.wrapping_add(hasher.finish());
            }
        }
        best32 = best32.min(start.elapsed().as_nanos() as u64);
        let start = Instant::now();
        for _ in 0..rounds {
            for &key in black_box(&keys) {
                let mut hasher = FnvHasher::default();
                hasher.write_u64(key);
                sum = sum.wrapping_add(hasher.finish());
            }
        }
        best64 = best64.min(start.elapsed().as_nanos() as u64);
        black_box(sum);
    }
    line("write_u32", best32, rounds as u64 * 1024);
    line("write_u64", best64, rounds as u64 * 1024);
}

fn map(rounds: usize) {
    let keys = numbers(10000);
    let mut fill = u64::MAX;
    let mut find = u64::MAX;
    let mut fill_own = u64::MAX;
    let mut find_own = u64::MAX;
    for _ in 0..9 {
        let start = Instant::now();
        for _ in 0..rounds {
            let mut map: FnvHashMap<u32, u32> = FnvHashMap::default();
            for &key in &keys {
                map.insert(key as u32, 1);
            }
            black_box(map.len());
        }
        fill = fill.min(start.elapsed().as_nanos() as u64);

        let mut map: FnvHashMap<u32, u32> = FnvHashMap::default();
        for &key in &keys {
            map.insert(key as u32, 1);
        }
        let mut sum: u64 = 0;
        let start = Instant::now();
        for _ in 0..rounds {
            for &key in &keys {
                if let Some(count) = map.get(&(key as u32)) {
                    sum += *count as u64;
                }
            }
        }
        find = find.min(start.elapsed().as_nanos() as u64);

        let start = Instant::now();
        for _ in 0..rounds {
            let mut map: HashMap<u32, u32> = HashMap::new();
            for &key in &keys {
                map.insert(key as u32, 1);
            }
            black_box(map.len());
        }
        fill_own = fill_own.min(start.elapsed().as_nanos() as u64);

        let mut map: HashMap<u32, u32> = HashMap::new();
        for &key in &keys {
            map.insert(key as u32, 1);
        }
        let start = Instant::now();
        for _ in 0..rounds {
            for &key in &keys {
                if let Some(count) = map.get(&(key as u32)) {
                    sum += *count as u64;
                }
            }
        }
        find_own = find_own.min(start.elapsed().as_nanos() as u64);
        black_box(sum);
    }
    let all = rounds as u64 * 10000;
    line("FnvHashMap, 10,000 inserts, each", fill, all);
    line("FnvHashMap, get", find, all);
    line("HashMap, 10,000 inserts, each", fill_own, all);
    line("HashMap, get", find_own, all);
}

pub fn all() {
    integers(10000);
    bytes("4 bytes", 4, 20000000);
    bytes("16 bytes", 16, 10000000);
    bytes("64 bytes", 64, 5000000);
    bytes("1 KiB", 1024, 300000);
    bytes("1 MiB", 1048576, 300);
    map(200);
}
