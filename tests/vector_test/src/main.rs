// Copyright 2026 The fnv-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Computes the hashes of the file named on the command line, which tests/oracle wrote. Its first lines say how to read
// it.

mod bytes;

use fnv::{FnvBuildHasher, FnvHasher};
use std::hash::{BuildHasher, Hash, Hasher};

// The number at `from`, and where the next one starts.
fn number(data: &[u8], from: usize) -> (u64, usize) {
    let mut i = from;
    let mut value: u64 = 0;
    while i < data.len() && data[i] != b' ' && data[i] != b'\n' {
        value = value * 10 + (data[i] - b'0') as u64;
        i += 1;
    }
    (value, i + 1)
}

fn hash_of(kind: u8, key: u64, pattern: u64, seed: u64, len: usize) -> u64 {
    let data = bytes::bytes(pattern, seed, len);
    if kind == b'd' {
        let mut hasher = FnvHasher::default();
        hasher.write(&data);
        return hasher.finish();
    }
    if kind == b'b' {
        let mut text = String::new();
        for &byte in &data {
            text.push((byte & 127) as char);
        }
        let mut hasher = FnvBuildHasher::default().build_hasher();
        (seed as u32).hash(&mut hasher);
        text.as_str().hash(&mut hasher);
        return hasher.finish();
    }
    let mut hasher = FnvHasher::with_key(key);
    let mut from = 0;
    for to in bytes::cuts(seed, len) {
        hasher.write(&data[from..to]);
        if kind == b'i' {
            bytes::integers(&mut hasher, seed ^ to as u64);
        }
        from = to;
    }
    hasher.finish()
}

fn main() {
    let mut passed = 0;
    let mut failed = 0;
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read(&path) {
        Ok(data) => data,
        Err(_) => {
            println!("cannot read {}", path);
            std::process::exit(2);
        }
    };
    let mut from = 0;
    while from < data.len() {
        let kind = data[from];
        let (key, next) = number(&data, from + 2);
        let (pattern, next) = number(&data, next);
        let (seed, next) = number(&data, next);
        let (len, next) = number(&data, next);
        let (hash, next) = number(&data, next);
        if hash_of(kind, key, pattern, seed, len as usize) == hash {
            passed += 1;
        } else {
            failed += 1;
            println!("wrong: the case at byte {}", from);
        }
        from = next;
    }
    println!("vector_test: {} passed, {} failed", passed, failed);
    if failed != 0 || passed < 2 {
        std::process::exit(1);
    }
}
