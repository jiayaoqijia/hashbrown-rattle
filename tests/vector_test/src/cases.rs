// Copyright 2026 The hashbrown-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The cases of the vector test, and what the library gives for them, as text. This file compiles against this library
// and against the Rust crate, so what it writes says where they differ. The two hash keys differently, so no line
// depends on the order of the slots: sums and counts stand for what an iterator gives.

use hashbrown::{HashMap, HashSet};

pub const GROUPS: usize = 8;

// How many calls `changes` makes.
pub const STEPS: usize = 40000;

pub const NAMES: [&str; 8] = [
    "insert, get, remove",
    "few keys, many changes",
    "growth",
    "iteration",
    "entry",
    "get_mut",
    "sets",
    "text keys",
];

// The calls of `changes`, so that the vector test can make them on a map with another hasher too.
pub trait Store {
    fn put(&mut self, key: u64, value: u64) -> Option<u64>;
    fn look(&self, key: u64) -> Option<u64>;
    fn has(&self, key: u64) -> bool;
    fn take(&mut self, key: u64) -> Option<u64>;
    fn size(&self) -> usize;
}

impl Store for HashMap<u64, u64> {
    fn put(&mut self, key: u64, value: u64) -> Option<u64> {
        self.insert(key, value)
    }

    fn look(&self, key: u64) -> Option<u64> {
        match self.get(&key) {
            Some(value) => Some(*value),
            None => None,
        }
    }

    fn has(&self, key: u64) -> bool {
        self.contains_key(&key)
    }

    fn take(&mut self, key: u64) -> Option<u64> {
        self.remove(&key)
    }

    fn size(&self) -> usize {
        self.len()
    }
}

pub struct Random {
    state: u64,
}

impl Random {
    pub fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    pub fn below(&mut self, end: u64) -> u64 {
        self.next() % end
    }
}

fn shown(value: Option<u64>) -> String {
    match value {
        Some(v) => format!("some {}", v),
        None => "none".to_string(),
    }
}

pub fn first_random(number: usize) -> Random {
    Random { state: number as u64 + 1 }
}

fn shown_ref(value: Option<&u64>) -> String {
    match value {
        Some(v) => format!("some {}", *v),
        None => "none".to_string(),
    }
}

pub fn group(number: usize) -> Vec<String> {
    let mut random = first_random(number);
    let mut out = Vec::new();
    match number {
        0 => {
            let mut map: HashMap<u64, u64> = HashMap::new();
            changes(&mut map, &mut random, &mut out, 1 << 40, STEPS)
        }
        1 => {
            let mut map: HashMap<u64, u64> = HashMap::new();
            changes(&mut map, &mut random, &mut out, 24, STEPS)
        }
        2 => growth(&mut out),
        3 => iteration(&mut random, &mut out),
        4 => entries(&mut random, &mut out),
        5 => in_place(&mut random, &mut out),
        6 => sets(&mut random, &mut out),
        _ => texts(&mut random, &mut out),
    }
    out
}

// Random inserts, lookups and removals of keys below `range`.
pub fn changes<M: Store>(map: &mut M, random: &mut Random, out: &mut Vec<String>, range: u64, steps: usize) {
    let mut keys: Vec<u64> = Vec::new();
    let mut step = 0;
    while step < steps {
        let pick = random.below(10);
        let key = if pick < 5 || keys.is_empty() {
            let key = random.below(range);
            keys.push(key);
            key
        } else {
            keys[random.below(keys.len() as u64) as usize]
        };
        if pick < 4 {
            let value = random.next();
            let old = map.put(key, value);
            out.push(format!("insert {} {} gives {} len {}", key, value, shown(old), map.size()));
        } else if pick < 7 {
            out.push(format!("get {} gives {} has {}", key, shown(map.look(key)), map.has(key)));
        } else {
            let old = map.take(key);
            out.push(format!("remove {} gives {} len {}", key, shown(old), map.size()));
        }
        step += 1;
    }
}

// Many keys, then each one looked up and half of them taken out.
fn growth(out: &mut Vec<String>) {
    let mut size = 1;
    while size <= 20000 {
        let mut map: HashMap<u64, u64> = HashMap::new();
        let mut i = 0;
        while i < size {
            map.insert(i * 7919, i);
            i += 1;
        }
        let mut found = 0;
        let mut i = 0;
        while i < size {
            if map.get(&(i * 7919)) == Some(&i) {
                found += 1;
            }
            i += 1;
        }
        let mut i = 0;
        while i < size {
            map.remove(&(i * 7919));
            i += 2;
        }
        let mut left = 0;
        let mut i = 0;
        while i < size {
            if map.contains_key(&(i * 7919)) {
                left += 1;
            }
            i += 1;
        }
        out.push(format!(
            "size {} found {} len {} left {} room {}",
            size,
            found,
            map.len(),
            left,
            map.capacity() >= map.len()
        ));
        size = size * 3 + 1;
    }
}

// What the iterators give, as counts and sums.
fn iteration(random: &mut Random, out: &mut Vec<String>) {
    let mut round = 0;
    while round < 40 {
        let mut map: HashMap<u64, u64> = HashMap::with_capacity(random.below(50) as usize);
        let count = random.below(300);
        let mut i = 0;
        while i < count {
            map.insert(random.below(500), random.below(1000));
            if random.below(4) == 0 {
                map.remove(&random.below(500));
            }
            i += 1;
        }
        let mut pairs = 0;
        let mut key_sum = 0;
        let mut value_sum = 0;
        let mut mixed = 0u64;
        for (k, v) in map.iter() {
            pairs += 1;
            key_sum += *k;
            value_sum += *v;
            mixed = mixed.wrapping_add(k.wrapping_mul(1_000_003) ^ *v);
        }
        let mut keys = 0;
        let mut key_sum_2 = 0;
        for k in map.keys() {
            keys += 1;
            key_sum_2 += *k;
        }
        let mut values = 0;
        let mut value_sum_2 = 0;
        for v in map.values() {
            values += 1;
            value_sum_2 += *v;
        }
        out.push(format!(
            "round {} len {} pairs {} keys {} values {} sums {} {} {} {} mixed {}",
            round,
            map.len(),
            pairs,
            keys,
            values,
            key_sum,
            key_sum_2,
            value_sum,
            value_sum_2,
            mixed
        ));
        round += 1;
    }
}

// Counting with `entry`.
fn entries(random: &mut Random, out: &mut Vec<String>) {
    let mut counts: HashMap<u64, u64> = HashMap::new();
    let mut i = 0;
    while i < 3000 {
        let key = random.below(200);
        let how = random.below(3);
        if how == 0 {
            *counts.entry(key).or_insert(0) += 1;
        } else if how == 1 {
            *counts.entry(key).or_insert_with(|| 10) += 2;
        } else {
            *counts.entry(key).or_default() += 3;
        }
        if i % 7 == 0 {
            out.push(format!("step {} key {} now {} len {}", i, key, shown_ref(counts.get(&key)), counts.len()));
        }
        i += 1;
    }
    let mut key = 0;
    while key < 200 {
        out.push(format!("count {} is {}", key, shown_ref(counts.get(&key))));
        key += 1;
    }
}

// Changing values through `get_mut`.
fn in_place(random: &mut Random, out: &mut Vec<String>) {
    let mut map: HashMap<u64, u64> = HashMap::new();
    let mut i = 0;
    while i < 2000 {
        let key = random.below(300);
        if random.below(2) == 0 {
            map.insert(key, i);
        }
        match map.get_mut(&key) {
            Some(value) => {
                *value = *value * 3 + 1;
                out.push(format!("change {} to {}", key, *value));
            }
            None => out.push(format!("change {} has none", key)),
        }
        i += 1;
    }
}

// A set of numbers.
fn sets(random: &mut Random, out: &mut Vec<String>) {
    let mut set: HashSet<u64> = HashSet::new();
    let mut i = 0;
    while i < 4000 {
        let item = random.below(700);
        let pick = random.below(3);
        if pick == 0 {
            out.push(format!("insert {} gives {} len {}", item, set.insert(item), set.len()));
        } else if pick == 1 {
            out.push(format!("contains {} gives {}", item, set.contains(&item)));
        } else {
            out.push(format!("remove {} gives {} len {}", item, set.remove(&item), set.len()));
        }
        i += 1;
    }
    let mut count = 0;
    let mut sum = 0;
    for item in set.iter() {
        count += 1;
        sum += *item;
    }
    out.push(format!("left {} sum {} empty {}", count, sum, set.is_empty()));
    set.clear();
    out.push(format!("cleared len {} empty {}", set.len(), set.is_empty()));
}

// Keys that are strings, looked up by `&str`.
fn texts(random: &mut Random, out: &mut Vec<String>) {
    let mut map: HashMap<String, u64> = HashMap::new();
    let mut i = 0;
    while i < 2000 {
        let name = format!("key-{}", random.below(400));
        if random.below(2) == 0 {
            let old = map.insert(name.clone(), i);
            out.push(format!("insert {} gives {}", name, shown(old)));
        } else {
            out.push(format!("get {} gives {}", name, shown_ref(map.get(name.as_str()))));
        }
        i += 1;
    }
}
