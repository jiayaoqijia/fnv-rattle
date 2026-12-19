// Copyright 2026 The fnv-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with the hashes of the Rust crate `fnv` 1.0.7.
//!
//! A line is `KIND KEY PATTERN SEED LENGTH HASH`, with all numbers in base 10. PATTERN, SEED and LENGTH name the bytes
//! (`bytes.rs`). The kinds are:
//!
//! - `d`: the default hasher, with all bytes at once
//! - `k`: `with_key(KEY)`, with the bytes in pieces
//! - `i`: the same, with one integer of each type after each piece
//! - `b`: `FnvBuildHasher`'s hash of a `(u32, String)`, or rather of its parts in turn

#[path = "../../vector_test/src/bytes.rs"]
mod bytes;

use fnv::{FnvBuildHasher, FnvHasher};
use std::hash::{BuildHasher, Hash, Hasher};
use std::io::Write;

fn main() {
    let path = std::env::args().nth(1).expect("the file to write");
    let mut out = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let mut random = bytes::Random { state: 20261220 };

    let mut lengths: Vec<usize> = (0..=300).collect();
    lengths.extend([(1 << 20) - 1, 1 << 20, 3_000_001]);
    for _ in 0..2000 {
        let wide = random.next() % 16;
        lengths.push((random.next() % (1 << wide)) as usize);
    }

    for len in lengths {
        for pattern in 0..5 {
            let seed = random.next();
            let data = bytes::bytes(pattern, seed, len);
            let mut line = |kind: char, key: u64, hash: u64| {
                writeln!(out, "{kind} {key} {pattern} {seed} {len} {hash}").unwrap();
            };

            let mut hasher = FnvHasher::default();
            hasher.write(&data);
            line('d', 0, hasher.finish());

            let key = match random.next() % 4 {
                0 => u64::MAX,
                1 => 0,
                _ => random.next(),
            };
            let mut plain = FnvHasher::with_key(key);
            let mut mixed = FnvHasher::with_key(key);
            let mut from = 0;
            for to in bytes::cuts(seed, len) {
                plain.write(&data[from..to]);
                mixed.write(&data[from..to]);
                bytes::integers(&mut mixed, seed ^ to as u64);
                from = to;
            }
            line('k', key, plain.finish());
            line('i', key, mixed.finish());

            let text: String = data.iter().map(|byte| (byte & 127) as char).collect();
            let mut hasher = FnvBuildHasher::default().build_hasher();
            (seed as u32).hash(&mut hasher);
            text.as_str().hash(&mut hasher);
            line('b', 0, hasher.finish());
        }
    }
}
