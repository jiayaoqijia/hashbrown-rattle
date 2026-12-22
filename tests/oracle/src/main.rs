// Copyright 2026 The hashbrown-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes what the Rust crate `hashbrown` 0.17.2 gives for each case of `tests/vector_test/src/cases.rs`, one line
//! for each case.

use std::io::Write;

#[path = "../../vector_test/src/cases.rs"]
mod cases;

fn main() {
    let stdout = std::io::stdout();
    let mut out = stdout.lock();
    for number in 0..cases::GROUPS {
        for line in cases::group(number) {
            writeln!(out, "{}", line).unwrap();
        }
    }
}
