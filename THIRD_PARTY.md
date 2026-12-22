# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `hashbrown`

Copyright (c) 2016 Amanieu d'Antras, under the [Apache License 2.0](licenses/hashbrown/LICENSE-APACHE) or the
[MIT license](licenses/hashbrown/LICENSE-MIT), at your choice. Its [repository](https://github.com/rust-lang/hashbrown)
lists who wrote it.

| Files | Follow |
|:--|:--|
| `map.rt`, `entry.rt`, `set.rt` and `iter.rt` in `hashbrown/src` | The interface of version 0.17.2, in its `src/map.rs` and `src/set.rs`: the names, the signatures and what each function does |
| `raw.rt` in `hashbrown/src` | The layout of its `src/raw.rs` and `src/control`: one control byte per slot, with 7 bits of the hash, an empty and a deleted byte, groups of 16 bytes, a probe that goes one group further each time, and the same rule for the capacity of a number of buckets |

The code inside is new, and has no `unsafe`. `tests/oracle` and `bench/rust` depend on the crate, and `cargo`
downloads it. No copy of it is in this repository.

## indexmap-rattle

[indexmap-rattle](https://github.com/jiayaoqijia/indexmap-rattle), by the same author and under the same license, is the
source of `hasher.rt` and most of `entry.rt` in `hashbrown/src`, of `proofs/Impls.antt`, of parts of
`specs/Map.antt`, and of the bad hasher in `tests/vector_test`. The benchmark follows its benchmark.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
