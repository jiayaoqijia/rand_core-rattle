# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `rand_core`

Copyright (c) 2018-2026 The Rand Project Developers and (c) 2014 The Rust Project Developers, under the
[MIT](licenses/rand_core/LICENSE-MIT) or [Apache-2.0](licenses/rand_core/LICENSE-APACHE) license, as you choose. Its
[COPYRIGHT](licenses/rand_core/COPYRIGHT) file is kept beside them.

| Files | Follow |
|:--|:--|
| `rand_core/src/lib.rt` | The traits of version 0.10.1, in its `src/lib.rs`: their names, their methods and what each is for |
| `rand_core/src/seedable_rng.rt` | `src/seedable_rng.rs`: the methods, and the step of PCG32 with its two constants that `seed_from_u64` runs |
| `rand_core/src/unwrap_err.rt` | `src/unwrap_err.rs` |
| `rand_core/src/utils.rt`, `rand_core/src/word.rt` | `src/utils.rs` and `src/word.rs`: the names, the signatures and what each function does |
| `rand_core/src/block.rt` | `src/block.rs`: the names, the signatures, and the order of the three cases of `next_u64_from_u32` |
| `example/src/main.rt` | The shape of the example in the documentation of `block`: a block generator in a type of its own |

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository. Two
numbers in `rand_core/proofs/Examples.antt` come from the crate's own tests and documentation. The loops that fill
bytes, the buffer's separate index, the contracts, the definitions and the proofs are new.

## PCG32

The generator that `seed_from_u64` runs is PCG-XSH-RR 64/32 by Melissa E. O'Neill, from
[pcg-random.org](https://www.pcg-random.org), with the multiplier of Knuth's MMIX and the increment that the Rust crate
chose. `rand_core/specs/Lib.antt` writes it down as arithmetic, and copies no code.

## The generators of the tests

`tests/oracle`, `tests/vector_test` and `bench` use a linear congruential generator with Knuth's MMIX constants and
blocks of numbers multiplied by 2654435761 or by 0x9E3779B97F4A7C15, both well known and without a single source. They
are there because they are easy to follow, not because they are good.

## Random numbers elsewhere in Rattle

The [README](README.md) names related work. Nothing here comes from it.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
