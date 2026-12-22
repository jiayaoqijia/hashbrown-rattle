// Copyright 2026 The hashbrown-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Goes over the cases and compares each line with that of the file named on the command line, which tests/oracle
// wrote.

mod cases;
mod crowded;

use cases::Store;
use crowded::Crowded;
use hashbrown::HashMap;

impl Store for HashMap<u64, u64, Crowded> {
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

// The calls of the first two groups again, on a map whose hasher starts every search at the same slot. Their answers
// have to be those of the first two groups, which the oracle checked.
fn crowded_group(number: usize, range: u64) -> (usize, usize) {
    let mut map: HashMap<u64, u64, Crowded> = HashMap::with_hasher(Crowded);
    let mut random = cases::first_random(number);
    let mut lines = Vec::new();
    cases::changes(&mut map, &mut random, &mut lines, range, cases::STEPS);
    let wanted = cases::group(number);
    let mut passed = 0;
    let mut failed = 0;
    let mut i = 0;
    while i < lines.len() {
        if i < wanted.len() && lines[i] == wanted[i] {
            passed += 1;
        } else {
            failed += 1;
        }
        i += 1;
    }
    if lines.len() != wanted.len() {
        failed += 1;
    }
    println!("{:<28} {:>8} cases, {} wrong", "the same, a bad hasher", lines.len(), failed);
    (passed, failed)
}

// The end of the line that starts at `from`.
fn line_end(data: &[u8], from: usize) -> usize {
    let mut i = from;
    while i < data.len() && data[i] != b'\n' {
        i += 1;
    }
    i
}

fn main() {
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
    let mut passed = 0;
    let mut failed = 0;
    let mut from = 0;
    for number in 0..cases::GROUPS {
        let lines = cases::group(number);
        let mut wrong = 0;
        for line in &lines {
            let end = line_end(&data, from);
            if from < data.len() && line.as_bytes() == &data[from..end] {
                passed += 1;
            } else {
                failed += 1;
                wrong += 1;
                if wrong <= 3 {
                    println!("wrong: {}", line);
                    if from < data.len() {
                        println!("   not: {}", String::from_utf8_lossy(&data[from..end]));
                    }
                }
            }
            from = end + 1;
        }
        println!("{:<28} {:>8} cases, {} wrong", cases::NAMES[number], lines.len(), wrong);
    }
    let (more, wrong) = crowded_group(0, 1 << 40);
    passed += more;
    failed += wrong;
    let (more, wrong) = crowded_group(1, 24);
    passed += more;
    failed += wrong;
    if from < data.len() {
        println!("the file has more lines than there are cases");
        failed += 1;
    }
    println!("vector_test: {} passed, {} failed", passed, failed);
    if failed != 0 || passed < 2 {
        std::process::exit(1);
    }
}
