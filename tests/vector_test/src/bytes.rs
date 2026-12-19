// Copyright 2026 The fnv-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The bytes that a line of the test file names. tests/oracle compiles this file too.

/// SplitMix64, by Sebastiano Vigna (public domain).
pub struct Random {
    pub state: u64,
}

impl Random {
    pub fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }
}

pub fn bytes(pattern: u64, seed: u64, len: usize) -> Vec<u8> {
    let mut random = Random { state: seed };
    let mut out: Vec<u8> = Vec::new();
    for i in 0..len {
        let byte = match pattern {
            0 => 0,
            1 => 255,
            2 => random.next() >> 56,
            3 => random.next() >> 60 | 240,
            _ => i as u64 & 255,
        };
        out.push(byte as u8);
    }
    out
}

/// Where to cut: up to 8 places, in order.
pub fn cuts(seed: u64, len: usize) -> Vec<usize> {
    let mut random = Random { state: seed ^ 0xadc83b19e793491b };
    let mut out: Vec<usize> = Vec::new();
    let mut at = 0;
    for _ in 0..random.next() % 8 {
        at += (random.next() % (len - at + 1) as u64) as usize;
        out.push(at);
    }
    out.push(len);
    out
}

/// Writes an integer of each type.
pub fn integers<H: std::hash::Hasher>(hasher: &mut H, seed: u64) {
    hasher.write_u8(seed as u8);
    hasher.write_u16(seed as u16);
    hasher.write_u32(seed as u32);
    hasher.write_u64(seed);
    hasher.write_usize(seed as usize);
    hasher.write_u128((seed as u128) << 64 | (seed ^ 0x5a5a) as u128);
    hasher.write_i8(seed as i8);
    hasher.write_i16(seed as i16);
    hasher.write_i32(seed as i32);
    hasher.write_i64(seed as i64);
    hasher.write_isize(seed as isize);
    hasher.write_i128((seed as i128) << 64 | (seed ^ 0xa5a5) as i128);
}
