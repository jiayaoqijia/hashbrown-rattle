---
name: hashbrown-rattle
description: "Use hashbrown-rattle, a proved `HashMap<K, V>` and `HashSet<T>` for Rattle, a hash table with groups of control bytes as in the Rust crate `hashbrown`, proved to behave as a map from keys to values for every steady hasher. Use when Rattle code (.rt files) needs a hash map or a hash set, when porting Rust code that uses `hashbrown` or `std::collections::HashMap`, or when a proof has to say what a map holds after inserts, removals and `entry`."
license: GPL-3.0-only
---

# hashbrown-rattle

A `HashMap` here has the layout of the Rust crate `hashbrown`: a control byte for each slot, groups of 16, tombstones
for removed pairs. Its contracts are proved, and they speak of keys and values only, so your own proofs can build on
them without knowing the table.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `hashbrown-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/hashbrown-rattle.git` beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "hashbrown_rattle")
   local_path_override(module_name = "hashbrown_rattle", path = "../hashbrown-rattle")
   ```

3. Add `"@hashbrown_rattle//hashbrown"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract that is proved with this library's contracts. Copy from
it, since every build of the library checks it.

## Call it

```rattle
use hashbrown::{HashMap, HashSet};

let mut stock: HashMap<&str, u32> = HashMap::new();
stock.insert("pear", 3);                         // Some(old value) if the key was there
if let Some(count) = stock.get("pear") { }
if let Some(count) = stock.get_mut("pear") { *count = count.saturating_add(1); }
*stock.entry("plum").or_insert(0) = 7;           // the value of a key, which is added if it's new
let gone = stock.remove("pear");                 // Some(value) if it was there
for (name, count) in stock.iter() { }            // in the order of the slots, which depends on the hash

let mut seen = HashSet::new();
let new = seen.insert(30);                       // true if it wasn't there
let there = seen.contains(&30);
```

There are also `with_capacity`, `with_hasher`, `with_capacity_and_hasher`, `len`, `is_empty`, `capacity`, `reserve`,
`clear`, `get_key_value`, `contains_key`, `remove_entry`, `keys`, `values`, `hasher` and `laws`. An entry has
`or_insert`, `or_insert_with`, `or_default` and `key`. A set has `new`, `with_capacity`, `with_hasher`,
`with_capacity_and_hasher`, `len`, `is_empty`, `capacity`, `insert`, `remove`, `contains`, `reserve`, `clear` and
`iter`.

Missing are `retain`, `drain`, `iter_mut`, `values_mut`, `into_iter`, `for` over `&map`, `and_modify`, a `match` on an
entry, `union` and the like, `Clone`, `Debug`, `==` and `HashTable`.

- **Keys** need an `Eq` and a `Hash` with laws. A derive gives them in a `.rt` file.
- **A look-up** takes a reference, as `&K`, or a `&str` for a `String`, and not a key by value.
- **Don't use keys that an attacker picks.** The hash has a fixed seed, so equal hashes can be made on purpose, and the
  map gets slow.
- **Another hasher** needs `impl SteadyHasher for …`, with a proof that it gives a key the same hash each time.
  [`tests/vector_test`](../../tests/vector_test) has one.
- **Don't rely on the order** of `iter`, `keys` and `values`. The contracts say that each pair comes once, and nothing
  about which comes first.

## Prove with it

A contract sees a `HashMap<K, V>` as the `List (K × V)` of the pairs in its slots, and a `HashSet<T>` as the `List T`
of its items. The words are in `Rattle.hashbrown.specs`:

| Word | Meaning |
|:--|:--|
| `found test pairs` | The pair whose key passes the test, as an `Option` |
| `lookup test pairs` | Its value. `lookup (eq key)` is the map as a function. |
| `Assigns eq key value old new` | What `insert` did: `.pairs other` says that `found (eq other) new` is the new pair if `eq key other`, and else what it was. `.size` gives the new length. |
| `Removes eq test old new` | What `remove` did: the key that passes the test has no pair, the others are as before |
| `Same eq old new` | What `reserve` did: every key has the pair that it had |
| `Enters eq key made before after lent` | What `or_insert` and the like did. `lent.old` is the value that they lend, `lent.new` the one that is there when you are done, and `made` what holds of a new value. |
| `Apart eq pairs` | No two keys are equal. Call `map.laws()`, which does nothing, to learn this. |
| `has test items` | Some item of a set passes the test |
| `Adds`, `Drops`, `Keeps` | What `insert`, `remove` and `reserve` of a set did, in terms of `has` |

The test of a look-up is `against Q-PartialEq.eq K-Borrow.borrowed key`. After `map.get(&n)` the fact is
`known.get.ensures.value`. After `map.insert(n, value)` the facts are `known.insert.ensures.value` (the old value is
`lookup … self.old`) and `.after` (`Assigns …`).

The default tactic often needs nothing more. This function in [`example`](../../example) is proved without one line
of proof:

```rattle
ghost { from Rattle.hashbrown.specs use has };

#[total]
pub fn add_twice(seen: &mut HashSet<u64>, item: u64) -> bool
    ensures { result ≡ false }
    ensures there { has (eqb item) seen.new ≡ true }
{
    seen.insert(item);
    seen.insert(item)
}
```

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes a while.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
