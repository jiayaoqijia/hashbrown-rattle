<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">hashbrown-rattle</h1>

<p align="center">
  <strong>A hash map and a hash set with groups of control bytes, proved to behave as a map</strong>
  <br />
  The Rust crate <a href="https://github.com/rust-lang/hashbrown"><code>hashbrown</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20hashbrown%200.17.2-168%2C680%20cases-blue" alt="tested against hashbrown 0.17.2: 168,680 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/rust-lang/hashbrown"><img src="https://img.shields.io/badge/port%20of-hashbrown-dea584?logo=rust&amp;logoColor=white" alt="port of: hashbrown" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

> [!IMPORTANT]
> **Don't use keys that an attacker picks:** the hash has a fixed seed, so many keys can be made to collide, and the map
> gets slow. **Missing:** `iter_mut`, `into_iter`, `retain`, `drain`, matching on an `Entry`, set operations such as
> `union`, `Clone`, SIMD and [others](#what-is-missing). **Tested, but not proved:** that it gives the same answers as
> the Rust crate.

`hashbrown` is the hash table behind Rust's `HashMap`. This is its `HashMap` and `HashSet` in Rattle, with the same
layout: a control byte for each slot, which holds 7 bits of the hash or says that the slot is empty or was emptied,
and a search that reads the control bytes a group of 16 at a time. The proofs show that the map behaves as a
mathematical map from keys to values, for every hash function that gives a key the same hash each time.

```rust
use hashbrown::{HashMap, HashSet};

let mut stock: HashMap<&str, u32> = HashMap::new();
stock.insert("pear", 3);
stock.insert("apple", 5);
stock.insert("fig", 2);
assert!(stock.insert("pear", 4) == Some(3));  // the old value comes back
assert!(stock.get("apple") == Some(&5));
assert!(stock.remove("fig") == Some(2));

let mut counts = HashMap::new();
for word in ["to", "be", "or", "not", "to", "be"] {
    let count: &mut u32 = counts.entry(word).or_insert(0);
    *count = count.saturating_add(1);
}
assert!(counts.get("be") == Some(&2));

let mut seen = HashSet::new();
assert!(seen.insert(30));
assert!(!seen.insert(30));  // it's there already
```

| Claim | Basis |
|:--|:--|
| The map is a function from keys to values: after `insert`, `remove`, `entry` or a write through `get_mut`, the key has its new value or none, and every other key has the value that it had. This holds for every steady hasher, and nothing reads or writes memory that it shouldn't | **Proved**, for every input |
| It gives the same answers as the Rust crate on 168,680 cases, also with a hasher that starts every search at the same slot | **Tested** |
| Filling a new map takes about as long as with the Rust crate. Other steps take up to three times as long, and a search for a key that isn't there up to six times | **Measured**, on one machine |
| How long a call takes, how much memory it uses, and what its timing gives away | **No claim** |

**Related work.** Rattle's standard library has a
[`HashMap`](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/library/std/src/collections/hash_map.rt)
of its own, which also follows `hashbrown`, and a
[`hash_table`](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/library/std/src/collections)
with marks. [indexmap-rattle](https://github.com/jiayaoqijia/indexmap-rattle) is a map that keeps the order of
insertion, by the same author. This one has the crate's control bytes and groups, and contracts that speak of keys and
values only.

## Features

- **Proved for every `K` and `V`**: each function does what its contract says, for all inputs and not only for tested
  ones.
- **Proved for every steady hasher**: if all keys get the same hash, the map is slow and still right.
- **The layout of the crate**: control bytes with 7 bits of the hash, an empty and a deleted byte, groups of 16, and
  the crate's rule for when the table grows.
- **No `unsafe`**: the table is a `Vec` of control bytes and a `Vec` of slots.
- **Every call ends**, and none panics, if your keys' `==` and hash, your hasher, your closures and your destructors
  do the same. A capacity above 2<sup>62</sup> ends the program, as running out of memory does.
- **Proved laws for callers**: `laws` tells a proof that no two keys of a map are equal.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more. Then, beside the `rattle` folder:

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

# This repository, beside it: check every proof, run the example
git clone https://github.com/jiayaoqijia/hashbrown-rattle.git
cd hashbrown-rattle
bazel build //...
bazel run //example

# Write the test cases with the Rust crate (Rust 1.85 or later), and compare them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release > ../vectors/hashbrown.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/hashbrown.txt
```

The first build also checks the proofs of Rattle's standard library, which takes a while. This library's own proofs
take about a minute more on 8 cores.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "hashbrown_rattle")
local_path_override(module_name = "hashbrown_rattle", path = "../hashbrown-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@hashbrown_rattle//hashbrown",
    ],
)
```

**Your own type as a key** needs an `Eq` and a `Hash` with laws, since the proofs rest on them. In a `.rt` file that is
what `#[derive(PartialEq, Eq, Hash)]` gives.

**Your own hasher** needs the trait `SteadyHasher`, with a proof that it gives a key the same hash each time.
[`tests/vector_test`](tests/vector_test) has one, with a proof of a few lines.

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. A contract sees a `HashMap` as
the list of the pairs in its slots, and a `HashSet` as the list of its items. The contracts say nothing of the order of
that list, which depends on the hashes. [`Map.antt`](hashbrown/specs/Map.antt) says what each function does to it.
This is what `insert` promises:

```
-- The key now has this value, and every other key has the pair that it had.
pub record Assigns (eq : K → K → Bool) (key : K) (value : V) (old new : List (K × V)) : Type 0 where
  pub pairs : (other : K)
      → found (eq other) new ≡ cond (eq key other) (some (stored key value (found (eq key) old))) (found (eq other) old)
  pub size : length new ≡ length old + cond (is_some (found (eq key) old)) 0 1
```

`found test pairs` is the pair whose key passes the test, and `lookup` its value. So `lookup (eq k)` is the map as a
function, and `Assigns` says that `insert` changes it at one key only. `insert` also gives back `lookup (eq key)` of
the map before it.

```mermaid
flowchart LR
    src["<b>hashbrown/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>hashbrown/specs</b><br/>what the contracts mean"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>hashbrown/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function of the map | Promise |
|:--|:--|
| `insert` | The key gets the new value and every other key keeps its pair. The old value comes back, if there was one. A key that was there stays as it was stored. |
| `entry` with `or_insert`, `or_insert_with`, `or_default` | They lend the value of the key. A key that is new gets the value that is given or made. What you write goes to this key only. |
| `get`, `get_key_value`, `contains_key` | They find the pair whose key is equal, if there is one. |
| `get_mut` | It lends the value of the key, if there is one. What you write goes to this key only. |
| `remove`, `remove_entry` | The key has no pair any more, every other key keeps its pair, and the pair or value that went comes back. |
| `len`, `is_empty`, `capacity` | The number of pairs, whether there are none, and at least the number of pairs. |
| `with_capacity`, `reserve` | The map has the same pairs as without them. |
| `clear` | No pair is left. |
| `iter`, `keys`, `values` | They give each pair, key or value once. |
| `laws` | It does nothing, and tells your proof that no two keys of a map are equal. |

The set's `insert` says whether the item is new, `remove` whether it was there, and `contains` whether it is there.
After `insert` the set has the item and every other item as before, and after `remove` it has the same items without
this one.

Inside, the proof shows that the table is always sound: each slot that has a pair has a control byte with 7 bits of
its key's hash, a search from the hash's home slot reaches the pair before it meets a group with an empty byte (or, if
there is none, the last scan does), no two keys are equal, and the count of empty bytes stays at or above what
`insert` may still use. Nothing overflows, and nothing reads outside its memory.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The contracts.** A proof shows that the code does what they say, not that they say what you want. They are the
  part to review: the ones in `map.rt`, `entry.rt`, `set.rt` and `iter.rt` in [`hashbrown/src`](hashbrown/src), and
  [`Map.antt`](hashbrown/specs/Map.antt).
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes, how much memory it uses or what can be learnt from its timing. A
program can still end because it has no stack or heap left. Nor do the contracts say that pairs are dropped when they
go.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list. RustSec lists no advisory for the Rust crate.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 631 | 381 | 2,244 |

Most of the proof is about the table: that a search finds a key wherever others were put and taken out, that the
tombstones of removed pairs keep the searches going, that a table that grows has the same pairs, and that the count
of empty slots keeps a search from going round for ever. A reader can skip that, since the build checks it. The
contracts and the specification have to be read.

## Design

The table has a number of buckets that is a power of two. Each has a slot, which holds a pair or nothing, and a
control byte:

- **Empty**, `0xFF`: no pair was ever here since the table was made. A search ends at it.
- **Deleted**, `0x80`: a pair was here and went. A search goes on past it, and `insert` may use it.
- **Full**, `0x00` to `0x7F`: the top 7 bits of the hash of the key in the slot.

A search starts at the slot that the low bits of the hash name, and reads a group of 16 control bytes from there. It
looks at the key only where the byte has the same 7 bits. If the group has an empty byte, the key isn't there.
Otherwise the search goes on to the next group, one group further each time than the time before.

```mermaid
flowchart LR
    key(["'fig'<br/>hash: top bits <b>0x2a</b>, low bits <b>3</b>"]) -- "home: slot 3" --> g
    subgraph g["a group of 16 control bytes, from slot 3"]
        direction LR
        b3["3<br/><b>0x11</b>"] --> b4["4<br/>0x80<br/>deleted"] --> b5["5<br/><b>0x2a</b>"] --> b6["6<br/>0xFF<br/>empty"]
    end
    b5 -- "the same 7 bits:<br/>compare the key" --> pair["slot 5<br/>'fig', 2"]
    classDef found fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef passed fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    class b5,pair found
    class b3,b4 passed
```

A table of `n` buckets holds at most 7/8 of `n` pairs, or `n - 1` when `n` is 8 or less, so that a search always
meets an empty byte. `growth_left` counts how many more empty bytes `insert` may fill. When it is 0, the table is
rebuilt: at the same size if half of the capacity or less is in use, which clears the tombstones, and twice as large or
more otherwise. If the probe sequence ever ran over every group without an end, a last scan over all slots would
still find the key, so the proof doesn't depend on how the groups fall.

A `HashSet` is a `HashMap` whose values are empty.

The Rust crate compares 16 control bytes at once with SIMD. Here a group is read one byte at a time, so the proof
can speak of each byte.

## API

| Part | `HashMap` |
|:--|:--|
| Create | `new`, `with_capacity`, `with_hasher`, `with_capacity_and_hasher` |
| Size | `len`, `is_empty`, `capacity`, `reserve`, `clear` |
| Add | `insert`, and `entry` with `or_insert`, `or_insert_with`, `or_default` and `key` |
| Find | `get`, `get_mut`, `get_key_value`, `contains_key` |
| Remove | `remove`, `remove_entry` |
| All pairs | `iter`, `keys`, `values` |
| For proofs | `laws`, `hasher` |

| Part | `HashSet` |
|:--|:--|
| Create | `new`, `with_capacity`, `with_hasher`, `with_capacity_and_hasher` |
| Size | `len`, `is_empty`, `capacity`, `reserve`, `clear` |
| Change | `insert`, `remove` |
| Find | `contains` |
| All items | `iter` |

A key can be looked up by what it borrows as, such as a `String` by a `&str`.

### What is missing

- **Of an entry**: `and_modify`, `insert`, `or_insert_with_key`, and a `match` on `Occupied` and `Vacant`. Here an
  `Entry` is a struct.
- **Of the map**: `retain`, `drain`, `extract_if`, `iter_mut`, `values_mut`, `into_iter`, `for` over `&map`,
  `shrink_to_fit`, `try_reserve`, `get_many_mut`, `map[&key]`, `Extend`, `FromIterator`, `From`, `Clone`, `Debug`,
  `==`, and the raw table API `HashTable`.
- **Of the set**: the operations on two sets, such as `union` and `is_subset`, and `get`, `take`, `replace`.
- **SIMD.** The crate compares a group of 16 bytes with one SSE2 instruction. Here the 16 bytes are read one by one.
- **Memory.** `remove` frees no memory, and the table doesn't shrink. `clear` frees it all.
- **Fewer empty bytes.** `remove` always leaves a deleted byte. The crate leaves an empty byte where no search can
  have passed the slot, so it rebuilds its table less often.
- **A hasher with random keys.** The one here has a fixed seed, so someone who picks the keys can give many of them the
  same hash and make the map slow. Don't use keys that an attacker picks.

## Use it with an AI model

[`skills/hashbrown-rattle`](skills/hashbrown-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function
promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/hashbrown-rattle
/plugin install hashbrown-rattle@hashbrown-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/hashbrown-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Count how often each word comes, and prove that a word that came is counted.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`hashbrown/src`](hashbrown/src) | The code, with its contracts: the table, the map, the set, the entries and the iterators |
| [`hashbrown/specs`](hashbrown/specs) | The definitions that the contracts use |
| [`hashbrown/proofs`](hashbrown/proofs) | The proofs |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that records what the Rust crate does |
| [`tests/vector_test`](tests/vector_test) | The proved program that compares with it |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program goes through 88,680 cases and compares each answer with that of the Rust crate 0.17.2: random
inserts, lookups and removals, on many keys and on only 24, maps that grow to 20,000 keys and lose half of them,
counts with `entry`, writes through `get_mut`, sets, and strings looked up by `&str`. The two use different hashes, so
no case depends on the order of the slots: what an iterator gives is compared by counts and sums. The first two groups,
80,000 cases, run once more on a map whose hasher starts every search at the same slot, and have to give the same
answers. That makes 168,680 in all. The [quickstart](#quickstart) has the
commands.

<details>
<summary><b>The proofs refused 18 of 26 planted bugs in a way that counts</b></summary>

Each bug changed one line of the code and kept its contracts. A refusal counts when the build leaves a contract goal
open, or when a proof stops at a value that the bug made wrong.

| Bug | Where | Refused by |
|:--|:--|:--|
| `find_insert_slot` takes a full slot | table | goal `returns` |
| The tag takes one bit too many | table | goal `returns` |
| `erase` leaves an empty byte instead of a tombstone | table | goal `returns-clause-parts` |
| `erase` doesn't count the pair that goes | table | goal `returns-clause-parts` |
| `put` doesn't count an empty slot that it fills | table | the proof of `put`, over `growth_left - 1` |
| A search takes a key that differs | lookup | goal `returns-then-not-eq_at` |
| `get` gives the pair in the next slot | lookup | the proof of `get`, over the slot |
| `insert` fills the last empty slot without growing | insert | goal `put-requires-clause-room` |
| `remove` forgets to take the pair out | remove | goal `in_bounds-value` |
| `remove` gives nothing back | remove | goal `returns` |
| `or_insert` doesn't grow a full table | entry | goal `put-at-requires-clause-room` |
| `buckets_for` gives too few buckets | growth | goal `returns` |
| `capacity_of` fills every bucket | growth | goal `returns` |
| The new table puts pairs under a wrong hash | growth | goal `put-requires-clause-hashed` |
| The new table skips every second slot | growth | the proof of `resized`, over `i + 2` |
| An iterator skips a pair | iteration | the proof of `next`, over `at + 2` |
| An iterator gives the same pair again | iteration | the proof of `next`, over `at` |
| The set's `remove` says the opposite | set | the proof of `remove`, over `false` |

Eight more are left out of the count. A search that stops at a tombstone was refused only by a loop invariant. Six
were refused only because a proof names a step or a fact that the bug took away or changed: a search that gives the
next slot, `put` that counts a tombstone as empty, `insert` that puts a second copy, `insert` that keeps the old value,
`contains_key` that says the opposite, and the set's `insert` that says new for an old item. One bug was accepted, and
rightly: `reserve` that rehashes in place while the table is up to full, instead of half full, still leaves room for
every pair asked for. It is slower, not wrong.

</details>

## Benchmarks

Nanoseconds for one step, with keys and values of 8 bytes, and the lower the better. `Rust` is `hashbrown` 0.17.2
with its default hash, foldhash, compiled by rustc 1.97 with LTO, and in the last column also with
`-C target-feature=+avx2`, which Rattle always assumes. This crate has Rattle's own hash for a `u64`, so the two don't
hash alike.

With 1,000 pairs:

| | This crate | Rust | Rust with AVX2 |
|:--|--:|--:|--:|
| `get`, the key is there | 2.54 | **2.19** | 2.30 |
| `get`, the key isn't there | 11.0 | 2.01 | **1.83** |
| `iter`, for each pair | 1.76 | **1.03** | 1.04 |
| `insert` into a new map, for each pair | **22.4** | 24.5 | 24.1 |
| The same, `with_capacity` | 14.4 | **5.47** | 6.28 |
| `insert`, the key is there | 3.52 | **3.37** | 3.68 |
| `remove`, then `insert` | **19.5** | 22.0 | 21.6 |
| `remove` of the oldest, then `insert` of a new key | 27.8 | **26.7** | 27.2 |
| `entry` with `or_insert`, the key is there | 3.93 | **2.90** | **2.90** |

With 1,000,000 pairs:

| | This crate | Rust | Rust with AVX2 |
|:--|--:|--:|--:|
| `get`, the key is there | 31.8 | 29.3 | **27.0** |
| `get`, the key isn't there | 41.8 | 10.8 | **8.53** |
| `iter`, for each pair | 7.81 | **2.71** | 2.99 |
| `insert` into a new map, for each pair | 84.1 | 82.6 | **82.4** |
| The same, `with_capacity` | 57.2 | **47.9** | 49.9 |
| `insert`, the key is there | 41.4 | **38.4** | 38.7 |
| `remove`, then `insert` | 103 | 98.6 | **94.6** |
| `remove` of the oldest, then `insert` of a new key | 144 | 104 | **94.0** |
| `entry` with `or_insert`, the key is there | 38.0 | **35.9** | 36.9 |

**Where it's slower.** A search for a key that isn't there takes 3 to 6 times as long as in the Rust crate. The crate
compares a group of 16 control bytes with one instruction, and this one reads them one at a time, and goes on to the
end of the group. With 1,000 pairs or more, a step of an iterator takes 1.7 to 2.9 times as long, and filling a map
that has the capacity 1.2 to 3 times. With 100,000 pairs, which no longer fit in the cache, finding or replacing a key
that is there takes twice as long, and exchanging the oldest pair for a new one 1.8 times. Filling a new map takes
about as long as in the crate, and with 1,000 pairs or fewer `remove` and `insert` are faster here.

These are the best of five runs on a shared cloud machine, so small differences mean little. `bazel run //bench` and
`cargo run --release` in `bench/rust` time the same source, also with 10 and 100,000 pairs.

## FAQ

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `hashbrown` there.

### Why can't I use a hasher with random keys?

The contracts promise that a key is found again, so a hasher has to give it the same hash each time. Rattle's
`RandomState` does that, but its contract doesn't say so, and a proof can only use what a contract says.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //hashbrown:hashbrown.dev` is faster than a build and lists the
goals that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/hashbrown-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

hashbrown-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study,
change and share it. If you distribute a program that contains it, that program has to be under a compatible license,
with its source.

The interface and the layout of the table follow [`hashbrown`](https://github.com/rust-lang/hashbrown), which is under
the [Apache License 2.0](licenses/hashbrown/LICENSE-APACHE) or the [MIT license](licenses/hashbrown/LICENSE-MIT). Its
authors have no part in this port. [THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
