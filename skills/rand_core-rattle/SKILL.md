---
name: rand_core-rattle
description: "Use rand_core-rattle, the traits of random number generators for Rattle with a proved block buffer and helpers. Use when Rattle code (.rt files) writes a random number generator, takes one as a parameter, seeds one, or buffers blocks of words, when porting Rust code that uses the `rand_core` crate (`Rng`, `RngCore`, `TryRng`, `SeedableRng`, `BlockRng`), or when a proof has to say which words and bytes a generator gives."
license: GPL-3.0-only
---

# rand_core-rattle

The interface of the Rust crate `rand_core` 0.10: `TryRng`, `Rng`, `SeedableRng`, `UnwrapErr`, the helpers in `utils`
and the buffer `block::BlockRng`. Its contracts are proved, so your own proofs can build on them. A contract says which
words and bytes come out. It never says that they are random: don't claim that from a proof.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `rand_core-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/rand_core-rattle.git` beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "rand_core_rattle")
   local_path_override(module_name = "rand_core_rattle", path = "../rand_core-rattle")
   ```

3. Add `"@rand_core_rattle//rand_core"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a generator, a contract and its proof. Copy from it, since every
build of the library checks it.

## The names, for code that comes from Rust

The names are those of `rand_core` 0.10. Code for 0.9 or older needs these changes, which are the Rust crate's own:

| Before 0.10 | Now |
|:--|:--|
| `RngCore`, `TryRngCore` | `Rng`, `TryRng` (the old names are deprecated stubs) |
| `rng.unwrap_err()` | `UnwrapErr(rng)` |
| `impls::next_u64_via_u32`, `fill_bytes_via_next` | `utils::next_u64_via_u32`, `utils::fill_bytes_via_next_word` |
| `impls::next_u32_via_fill`, `next_u64_via_fill` | `utils::next_word_via_fill::<u32, _>`, `::<u64, _>` |
| `le::read_u32_into`, `read_u64_into` | `utils::read_words`, which returns the array |
| `block::BlockRngCore`, its `Results` | `block::Generator`, its `Output` |
| `BlockRng64` | `BlockRng`, over a generator with `Output = [u64; N]` |
| `generate_and_set(n)`, `reset()`, `index()` | `reset_and_skip(n)`, `reset_and_skip(0)`, `word_offset()` |
| `from_os_rng`, `OsRng`, `fill_via_u32_chunks` | Not in 0.10, and not here |

## What differs from the Rust crate

- **A seed is `[u8; N]`, and `N` is the trait's parameter**: `impl SeedableRng<32> for MyRng`, with no `type Seed`.
- **A generator fills in ghost members.** `TryRng` has `gives_u32`, `gives_u64`, `gives_bytes` and `fails`;
  `SeedableRng` has `seeded`; `Generator` has `block`. They say what the methods give, and the build proves that the
  methods do so. Writing `λ _ _ _. ⊤` is allowed and proves at once, but then nothing is known of the output.
- **`BlockRng` is not a `TryRng`**, as in the Rust crate. Put it in a struct of your own and call `next_word`,
  `next_u64_from_u32` and `fill_bytes` from your impl.
- **No `dyn` generators and no `?Sized`.** Take `R: Rng` or `&mut R`.
- **`&mut R` and `Box<R>` are generators** if `R` is. Other `DerefMut` types are not.
- **The provided methods can't be overridden**: `seed_from_u64`, `from_rng`, `try_from_rng`, `fork`, `try_fork`.
- **A closure for `fill_bytes_via_next_word`** has to be `Drop` and without a `requires` of its own.
  `|| rng.try_next_u64()` is.
- **An error type needs no `core::error::Error`**, and the message of `UnwrapErr`'s panic doesn't show the error.
- **`Infallible` results** are matched with one arm: `match rng.try_next_u32() { Ok(x) => x }`.

## Write a generator

```rattle
use rand_core::block::{BlockRng, Generator};
use rand_core::{Infallible, Rng, SeedableRng, TryRng};

#[derive(Drop)]
pub struct Counter {
    next: u32,
}

impl Generator for Counter {
    type Output = [u32; 4];

    ghost block = { specs.count };          // a function: the state ↦ (the block, the next state)

    #[total]
    fn generate(&mut self, output: &mut [u32; 4]) {
        let n = self.next;
        *output = [n, n.wrapping_add(1), n.wrapping_add(2), n.wrapping_add(3)];
        self.next = n.wrapping_add(4);
    }
}
```

with, in the crate's `specs/Lib.antt`,

```
abbrev pub count : ℕ → List ℕ × ℕ
count next = ([ next, (next + 1) % 2 ^ 32, (next + 2) % 2 ^ 32, (next + 3) % 2 ^ 32 ], (next + 4) % 2 ^ 32)
```

A struct without a `Model` is a record of its fields to a contract, and a tuple struct has `field-0`. So the ghost
members of a wrapper read `it.field-0.core`, and `specs.left it.field-0.index it.field-0.results` for the words that
its `BlockRng` has left. [`example/src/main.rt`](../../example/src/main.rt) has all of them.

## Prove with it

`Rattle.rand_core.specs` has the definitions:

| Word | Meaning |
|:--|:--|
| `draw gen count left core` | The next `count` words, what is left of the block afterwards, and the generator afterwards. `left` is what remains of the last block, and `gen` is the generator's `block` |
| `left index results` | The words that a `BlockRng` has left: `drop index results` |
| `skip gen n core` | What `reset_and_skip n` leaves |
| `offset n left` | What `word_offset` returns |
| `bytes of words` | The bytes of some words, where `of` gives one word's bytes |
| `words_for size len` | How many words fill `len` bytes: `len / size`, rounded up |
| `words of size count bytes` | `count` words read from bytes |
| `seed len state` | The seed that `seed_from_u64` makes |
| `le count n` | The `count` bytes of a number, lowest first |
| `TwoWords`, `FailsInTwo`, `Drawn`, `SeededBy` | What `next_u64_via_u32`, `fill_bytes_via_next_word` and `from_rng` say of a generator that is known only by its ghost members |

What the calls promise, for `rng : BlockRng<G>` with `gen = G-Generator.block`:

| After | The fact says |
|:--|:--|
| `BlockRng::new(core)` | `left result.index result.results ≡ []`, and `result.core ≡ core` |
| `rng.next_word()` | `draw gen 1 (left old) old.core ≡ ([ result ], left new, new.core)` |
| `rng.next_u64_from_u32()` | `draw gen 2 (left old) old.core ≡ ([ result % 2 ^ 32, result / 2 ^ 32 ], left new, new.core)` |
| `rng.fill_bytes(dest)` | With `drawn = draw gen (words_for BYTES (length dest.old)) (left old) old.core`: `dest.new ≡ take (length dest.old) (bytes le drawn.0)`, `left new ≡ drawn.1`, `new.core ≡ drawn.2` |
| `rng.reset_and_skip(n)` | `(left new, new.core) ≡ skip gen n old.core` |
| `rng.word_offset()` | `result ≡ offset N (length (left now))` |
| `rng.remaining_results()` | `result.now ≡ left now` |
| `BlockRng::reconstruct(core, words)` | `None` and `N ≤ length words`, or `Some rng` with `left rng ≡ words` and `rng.core ≡ core` |
| `R::seed_from_u64(state)` | `seeded (seed N state) result` |
| `utils::read_words(src)` | `result ≡ words of_le BYTES N src.now`, and `length src.now ≡ BYTES * N` |

`Rattle.rand_core.specs.Lemmas` has the laws that callers need:

| Lemma | Says |
|:--|:--|
| `draw-split gen first second left core` | Drawing `first + second` words is drawing `first` and then `second`: the stream can be cut anywhere |
| `draw-within gen count left core fits` | While `count ≤ length left`, the words are `take count left`, and no block is made |
| `draw-all gen left core` | `draw gen (length left) left core ≡ (left, [], core)` |
| `draw-block gen core word rest is` | With nothing left, a whole block is drawn: from `(gen core).0 ≡ word ∷ rest` |
| `draw-one`, `draw-fresh` | One word: the first that is left, or the first of a new block |
| `bytes-append`, `bytes-one`, `length-bytes` | The bytes of words that are put together, of one word, and how many there are |
| `words_for-exact`, `words_for-more` | `words_for size (size * count) ≡ count`, and one more for a shorter tail |
| `words-next`, `length-words` | One more word read, and how many words there are |
| `pcg_bytes-next`, `length-pcg_bytes` | The seed's bytes, four at a time |

For a generator with literal blocks, the default tactic `auto` often computes `draw` by itself: the example's `across`
needs no lemma. For a loop or for blocks of any size, state the step as a lemma on plain variables and use `draw-split`.

## Mind these rules

- **`next_u64_from_u32` with one word left** takes that word as the low half and the first word of a new block as the
  high half. It skips nothing.
- **`fill_bytes` drops the rest of a word** that it used in part, and never more. Seven bytes take two `u32` words.
- **`word_offset` is 0** both on a new buffer and after the last word of a block.
- **`reset_and_skip(n)` panics for `n ≥ N`**, except that `reset_and_skip(0)` never does and makes no block.
- **`next_u64_from_u32` panics if a block has one word**, and `new` if it has none.
- **`read_words` panics** unless the slice has exactly the bytes of the words.
- **`UnwrapErr` panics** when its generator returns an error.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
