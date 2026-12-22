// Copyright 2026 The hashbrown-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times a map. This file also compiles against the Rust crate `hashbrown`, with which it compares: see README.md.

use crate::map::Map;
use std::hint::black_box;
use std::time::Instant;

fn report(name: &str, size: usize, start: Instant, steps: usize) {
    let nanos = start.elapsed().as_nanos() as u64;
    let hundredths = nanos * 100 / steps as u64;
    println!("{:<34} {:>8} {:>5}.{:02} ns", name, size, hundredths / 100, hundredths % 100);
}

fn next(state: u64) -> u64 {
    state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407)
}

const STEPS: usize = 10_000_000;

fn full(size: usize) -> Map<u64, u64> {
    let mut s: Map<u64, u64> = Map::new();
    for i in 0..size {
        s.insert(i as u64 * 7, i as u64);
    }
    s
}

// Random keys of the map, or if `offset` isn't 0, of none.
fn keys(size: usize, offset: u64) -> Vec<u64> {
    let mut keys: Vec<u64> = Vec::new();
    let mut state: u64 = 20261220;
    for _ in 0..size {
        state = next(state);
        keys.push((state >> 33) % size as u64 * 7 + offset);
    }
    keys
}

fn looked(name: &str, size: usize, offset: u64) {
    let s = full(size);
    let keys = keys(size, offset);
    let rounds = STEPS / size;
    let mut sum: u64 = 0;
    let start = Instant::now();
    for _ in 0..rounds {
        for key in &keys {
            if let Some(value) = s.get(black_box(key)) {
                sum = sum.wrapping_add(*value);
            }
        }
    }
    black_box(sum);
    report(name, size, start, rounds * size);
}

fn fill(size: usize) {
    let rounds = STEPS / size;
    let start = Instant::now();
    for _ in 0..rounds {
        black_box(full(black_box(size)));
    }
    report("insert, from an empty map", size, start, rounds * size);
}

fn fill_reserved(size: usize) {
    let rounds = STEPS / size;
    let start = Instant::now();
    for _ in 0..rounds {
        let mut s: Map<u64, u64> = Map::with_capacity(size);
        for i in 0..size {
            s.insert(black_box(i as u64 * 7), i as u64);
        }
        black_box(&s);
    }
    report("insert, with the capacity", size, start, rounds * size);
}

fn replace(size: usize) {
    let mut s = full(size);
    let keys = keys(size, 0);
    let rounds = STEPS / size;
    let start = Instant::now();
    for _ in 0..rounds {
        for &key in &keys {
            black_box(s.insert(black_box(key), 1));
        }
    }
    report("insert, the key is there", size, start, rounds * size);
}

fn swap_out(size: usize) {
    let mut s = full(size);
    let keys = keys(size, 0);
    let rounds = STEPS / size;
    let start = Instant::now();
    for _ in 0..rounds {
        for key in &keys {
            if let Some(value) = s.remove(black_box(key)) {
                s.insert(*key, value);
            }
        }
    }
    report("remove, then insert", size, start, rounds * size);
}

fn walk(size: usize) {
    let s = full(size);
    let rounds = STEPS / size;
    let mut sum: u64 = 0;
    let start = Instant::now();
    for _ in 0..rounds {
        for (key, value) in black_box(&s).iter() {
            sum = sum.wrapping_add(*key ^ *value);
        }
    }
    black_box(sum);
    report("a step of an iterator", size, start, rounds * size);
}

fn count(size: usize) {
    let mut s = full(size);
    let keys = keys(size, 0);
    let rounds = STEPS / size;
    let start = Instant::now();
    for _ in 0..rounds {
        for &key in &keys {
            *s.entry(black_box(key)).or_insert(0) += 1;
        }
    }
    black_box(&s);
    report("entry, or_insert, the key is there", size, start, rounds * size);
}

// The size stays, and no key comes back.
fn churn(size: usize) {
    let mut s = full(size);
    let rounds = STEPS / size;
    let mut old: u64 = 0;
    let mut new: u64 = size as u64 * 7;
    let start = Instant::now();
    for _ in 0..rounds * size {
        black_box(s.remove(black_box(&old)));
        s.insert(new, 1);
        old += 7;
        new += 7;
    }
    report("remove the oldest, insert", size, start, rounds * size);
}

pub fn all() {
    for size in [10, 1000, 100_000, 1_000_000] {
        looked("get, the key is there", size, 0);
        looked("get, the key isn't there", size, 3);
        walk(size);
        fill(size);
        fill_reserved(size);
        replace(size);
        swap_out(size);
        churn(size);
        count(size);
    }
}
