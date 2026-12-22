# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**The map behaves as a mathematical map from keys to values.** A contract sees a map as the list of the pairs in its
slots, and `lookup (eq key)` of that list as its value for a key. `insert`, `remove`, `remove_entry`, `entry` and a
write through `get_mut` change that value at their own key only, and `get`, `get_key_value` and `contains_key` give
it. No two keys of a map are equal. This holds for every type of key and value, every number of pairs, every sequence
of calls, and every hasher that gives a key the same hash each time. A bad hasher, even one that gives all keys the
same hash, makes a map slow and not wrong. The contracts are in `map.rt`, `entry.rt`, `set.rt` and `iter.rt` in
[`hashbrown/src`](hashbrown/src), and their words in [`Map.antt`](hashbrown/specs/Map.antt).

**The table is sound after every call.** Each full slot has the top 7 bits of its key's hash as its control byte, a
search reaches it, empty and deleted bytes are where the slots are free, and `growth_left` never counts more empty bytes
than there are. `raw.rt` has these as contracts, and `Slots.antt` and `Table.antt` define them.

**They panic only where a contract says so, and always end.** None does. A capacity above 2<sup>62</sup>, in
`with_capacity` or `reserve`, ends the program as running out of memory does. The proof assumes that your own code
that they call doesn't panic and ends: the `==` and the hash of your keys, your hasher, the closure that you give to
`or_insert_with`, and the destructors of your keys and values.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate uses `unsafe` or calls foreign code. None sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

A program of yours that uses the map needs its own build, and gets its own proof.

## What is only tested

| Part | Test |
|:--|:--|
| That it gives the same answers as the Rust crate 0.17.2 | The vector test, with the cases in [README.md](README.md#tests). The contracts say nothing of the crate |
| The order in which `iter`, `keys` and `values` give the pairs | The proof says that each pair comes once, in the order of the slots. That order depends on the hash, so the test compares counts and sums only |
| The benchmark program | It is built and proved like the others, and its times are measured |

## What is not proved

| Question | What there is instead |
|:--|:--|
| Is it fast? Finding, adding and removing a pair should take constant time on average | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Can someone make it slow by picking the keys? | Yes. The hash has a fixed seed |
| How much memory does it use? `remove` frees nothing, and the table doesn't shrink | Nothing |
| Are pairs dropped as soon as they go, and once? | Nothing |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **Your keys.** Rattle asks for a proof that `==` is an equivalence, and that equal keys have equal hashes. A derive
  has it.
- **Your hasher**, if you bring one. The trait `SteadyHasher` asks for a proof that it gives a key the same hash each
  time.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The last check was of a copy of this repository, with Bazel's disk cache from earlier builds.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
