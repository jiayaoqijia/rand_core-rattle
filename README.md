<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">rand_core-rattle</h1>

<p align="center">
  <strong>The traits of random number generators, with proved plumbing</strong>
  <br />
  The Rust crate <a href="https://github.com/rust-random/rand_core"><code>rand_core</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20rand__core%200.10.1-34%2C369%20answers-blue" alt="tested against rand_core 0.10.1: 34,369 answers" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/rust-random/rand_core"><img src="https://img.shields.io/badge/port%20of-rand__core-dea584?logo=rust&amp;logoColor=white" alt="port of: rand_core" /></a>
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
> **A proof here is about which bytes come out of a given stream, not about how good the stream is.** This library is
> an interface. It makes no random numbers, and nothing in it says that a generator is random, unpredictable or safe
> for keys. Three things are tested and not proved: that a call panics where its contract allows a panic, what
> `fill_bytes_via_next_word` leaves in the slice when it returns an error, and that `Generator::drop` is called when a
> buffer is dropped. What `Debug` prints is neither proved nor tested.

`rand_core` is the small crate under Rust's `rand`: the traits that every generator implements, and the plumbing that
most of them share. The plumbing is where generators that should agree come to differ: which half of a `u64` comes
first, what happens to the last word of a block, how many words seven bytes cost. Here each of those rules is written
down once as a definition, and the code is proved to follow it for every generator, every block size and every order of
calls.

A generator says in a ghost member which blocks it makes, and the buffer's contract then says which words come out:

```rust
impl Generator for Counter {
    type Output = [u32; 4];

    ghost block = { specs.count };

    #[total]
    fn generate(&mut self, output: &mut [u32; 4]) {
        let n = self.next;
        *output = [n, n.wrapping_add(1), n.wrapping_add(2), n.wrapping_add(3)];
        self.next = n.wrapping_add(4);
    }
}

/// Takes three words and then a `u64` from a new buffer over a counter that starts at `start`.
#[total]
pub fn across(start: u32) -> (u32, u32, u32, u64)
    requires { start + 4 < 2 ^ 32 }
    ensures { result ≡ (start, start + 1, start + 2, start + 3 + 2 ^ 32 * (start + 4)) }
{
    let mut rng = BlockRng::new(Counter { next: start });
    let a = rng.next_word();
    let b = rng.next_word();
    let c = rng.next_word();
    let d = rng.next_u64_from_u32();
    (a, b, c, d)
}
```

The `u64` is made across two blocks, and the build proves which two words it is made of.

| Claim | Basis |
|:--|:--|
| `BlockRng` gives the words of its generator's blocks in order, with the rules at a block's end that the definition states, whatever the calls | **Proved**, for every generator, block size and word type |
| `seed_from_u64`, the helpers in `utils` and `read_words` give exactly the bytes and words of their definitions | **Proved**, for every input |
| A panic is possible only where a contract names it | **Proved** |
| It gives the same answers as the Rust crate 0.10.1, in 34,369 cases, and panics at the same 7 calls | **Tested** |
| It is about as fast as the Rust crate: from 2.2 times as fast to 1.7 times as slow, by the call | **Measured**, on one machine |
| A generator is random, unpredictable, or fit for cryptography | **No claim**, here or in any contract |

**Related work.** A search of GitHub on 21 December 2026 found no other port of `rand_core` or `rand` to Rattle.
Generators themselves exist:

- [apenugon/rattle-seeds](https://github.com/apenugon/rattle-seeds/tree/93962b78623c50eece71e7803cc2682968bd0d36/fastrand)
  has `fastrand`: the Wyrand generator, bounded sampling, a shuffle and a ChaCha20 block, each proved equal to its
  definition. It is a generator of its own, without the traits of `rand_core`.
- Rattle's standard library has the
  [`getrandom` system call](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/library/std/src/os/linux.rt),
  with a contract about the call and none about the bytes.

This one has no generator. It adds the interface that generators share, with contracts that let a caller reason about
any of them.

## Features

- **The interface of `rand_core` 0.10.1**: `TryRng`, `Rng`, `TryCryptoRng`, `CryptoRng`, `SeedableRng`, `UnwrapErr`,
  `utils` and `block`, with [a few differences](#what-is-missing) that Rattle's types ask for.
- **Generators with contracts.** Each trait has ghost members in which an impl says what it gives, so a function that
  takes any `R: Rng` can be proved against what `R` promises.
- **One definition of the buffer's stream**, `draw`, with which every method of `BlockRng` is stated, and laws for
  cutting the stream anywhere.
- **The rules at a block's end are proved and tested**, each with a planted bug that the build refuses.
- **The seed of `seed_from_u64` from a written definition** of PCG32, which the proof checker also runs on the numbers
  that the Rust crate's own tests expect.
- **No `unsafe`, no dependencies.**

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)
```

Then get this repository beside it, check every proof, and run the tests:

```bash
git clone https://github.com/jiayaoqijia/rand_core-rattle.git
cd rand_core-rattle
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/rand_core.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/rand_core.txt

# Make the seven calls that must panic
sh tests/panics.sh
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs take a minute more. The example prints `7 8 9 47244640266` and a second line.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "rand_core_rattle")
local_path_override(module_name = "rand_core_rattle", path = "../rand_core-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@rand_core_rattle//rand_core",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. These are the definitions that
the contracts rest on, from [`rand_core/specs/Lib.antt`](rand_core/specs/Lib.antt). A block and a slice are lists, `∷`
puts an item in front of a list, and `gen` is a generator's `block`: a function from its state to a block and the next
state.

```
-- The words to take from: what is left of the last block, or a new block if nothing is.
refill gen [] core = gen core
refill _ (word ∷ left) core = (word ∷ left, core)

-- The next `count` words, what is left afterwards, and the generator afterwards.
draw _ zero left core = ([], left, core)
draw gen (suc count) left core =
    let now = refill gen left core in
    let more = draw gen count (drop 1 now.0) now.1 in
    (take 1 now.0 ++ more.0, more.1, more.2)

-- The bytes of some words, and how many words of `size` bytes fill `len` bytes.
bytes _ [] = []
bytes of (word ∷ rest) = of word ++ bytes of rest
words_for size len = (len + (size - 1)) / size

-- PCG32, and the seed of `len` bytes that `seed_from_u64` makes from a state.
pcg_next state = (state * 6364136223846793005 + 11634580027462260723) % 2 ^ 64
pcg_output state = rotate_right 32 (bit_xor (state / 2 ^ 18) state / 2 ^ 27 % 2 ^ 32) (state / 2 ^ 59)
pcg_bytes zero _ = []
pcg_bytes (suc count) state = le 4 (pcg_output (pcg_next state)) ++ pcg_bytes count (pcg_next state)
seed len state = take len (pcg_bytes (words_for 4 len) state)
```

```mermaid
flowchart LR
    src["<b>rand_core/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>rand_core/specs</b><br/>which words come out"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>rand_core/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

In this table `left` stands for the words that a buffer has left of its last block, and `core` for its generator.

| Function | Promise |
|:--|:--|
| `Rng::next_u32`, `next_u64`, `fill_bytes` | What the generator's `gives_u32`, `gives_u64` and `gives_bytes` say of the state before, the result and the state after |
| `UnwrapErr`, `&mut R`, `Box<R>` | The same as the generator inside. `UnwrapErr` can panic only from a state of which the generator says that it may fail |
| `SeedableRng::seed_from_u64` | The generator is made from `seed N state` |
| `from_rng`, `try_from_rng`, `fork`, `try_fork` | The generator is made from `N` bytes that the other one gave, or the other one failed |
| `utils::next_u64_via_u32` | `low + 2 ^ 32 * high`, where `low` is the first word that the generator gave and `high` the second; or an error at the first or at the second |
| `utils::fill_bytes_via_next_word` | With `Ok`, the closure was called `words_for size len` times in a row, and the slice has the first `len` bytes of those words, each word lowest byte first |
| `utils::next_word_via_fill` | The word of the bytes that the generator gave, lowest first |
| `utils::read_words` | `words`: word `i` is read from the bytes `i * size` to `(i + 1) * size`, lowest first. It can panic only if the slice doesn't have `size * N` bytes |
| `BlockRng::new` | Nothing is left, and the generator is the given one. It can panic only if a block has no words |
| `BlockRng::next_word` | `draw gen 1 left core` is the result, with what is left and the generator afterwards |
| `BlockRng::next_u64_from_u32` | `draw gen 2 left core` is the low half and then the high half. It can panic only if a block has fewer than two words |
| `BlockRng::fill_bytes` | The slice has the first `len` bytes of `draw gen (words_for size len) left core`, and the buffer is left as that `draw` says |
| `BlockRng::reset_and_skip` | `skip`: nothing is left for 0, and otherwise a new block without its first `n` words. It can panic only if `n` isn't 0 and a block has no more than `n` words |
| `BlockRng::word_offset` | 0 if nothing is left, and otherwise the block's size less what is left |
| `BlockRng::remaining_results` | The words that are left |
| `BlockRng::reconstruct` | `None` if there are as many words as a block has or more, and otherwise a buffer with exactly those words left |

Every call ends. A method of a generator that is a type parameter may itself panic, and such a panic passes through.

#### The rules at a block's end

These follow from `draw`. Each is a case that the proof checker computes in
[`rand_core/proofs/Examples.antt`](rand_core/proofs/Examples.antt) or a lemma, and has cases in the tests and a planted
bug:

| Rule | Where it shows |
|:--|:--|
| A new block is made only when a word is needed and none is left. Taking the last word of a block makes none | `draw-to_the_end` |
| `next_u64_from_u32` with two or more words left takes two, the first one low | `draw-within` |
| With one word left, that word is the low half, and the first word of a new block is the high half. No word is skipped | `draw-across` |
| With no word left, the first two words of a new block are the two halves | `draw-block` |
| `fill_bytes` takes one word for every `size` bytes, across as many blocks as it takes | `draw-split` |
| For a tail of fewer than `size` bytes it takes one more word, writes that word's first bytes, and drops the rest of it. It never drops a whole word | `words_for-seven` |
| `fill_bytes` of no bytes changes nothing, and makes no block | `draw _ zero` |
| `reset_and_skip(0)` drops what is left and makes no block. `reset_and_skip(n)` makes one at once | `skip-none`, `skip-one` |
| `word_offset` is 0 both before a block's first word and after its last | `offset-ends` |

[`rand_core/specs/Lemmas.antt`](rand_core/specs/Lemmas.antt) has laws for callers:

| Lemma | Says |
|:--|:--|
| `draw-split` | Drawing `first + second` words is drawing `first` and then `second` from what that left: the stream can be cut anywhere |
| `draw-within` | While enough words are left, they are taken in order, and no block is made |
| `draw-all`, `draw-block` | All that is left; a whole new block |
| `draw-one`, `draw-fresh` | One word: the first that is left, or the first of a new block |
| `bytes-append`, `length-bytes` | The bytes of words that are put together, and how many there are |
| `words_for-exact`, `words_for-more` | `count` words for `size * count` bytes, and one more for a shorter tail |
| `words-next`, `length-words` | One more word read from bytes, and how many words there are |
| `pcg_bytes-next`, `length-pcg_bytes` | The seed's bytes, four at a time |

[`example`](example) is a counter behind a `BlockRng`. Its `across` is proved from the contracts above alone.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definitions and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. They are the part to review: the definitions above, and the contracts in [`rand_core/src`](rand_core/src). The
  proof checker also computes [known values](rand_core/proofs/Examples.antt) from the definitions.
- **What a generator says of itself.** An impl fills in the ghost members, and the build proves that its methods do
  what they say. If they say `⊤`, a proof about its output says nothing.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about randomness, about how long a call takes or what can be learnt from its timing. A program
can still end because it has no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 444 | 181 | 879 |

That is about two lines of proof for each line of code. Nearly all of them are about three loops: the one that fills a
seed, and the two that fill bytes from words. Each needs the same few facts about lists, such as that writing a word
after `at` bytes leaves the first `at` bytes alone. The three cases of `next_u64_from_u32`, and every check that an
index is in bounds, took no lines: the default tactic proves them.

## Design

**The traits.** A generator is, to a contract, what its methods may give. `TryRng` carries that as relations between
the state before, the value and the state after, since a source such as the operating system's is no function of what
the program holds. A generator that computes its output fills them with equations.

```mermaid
flowchart TB
    try["<b>TryRng</b><br/>gives_u32 · gives_u64 · gives_bytes · fails"]
    rng["<b>Rng</b><br/>every TryRng that can't fail"]
    unwrap["<b>UnwrapErr</b><br/>panics where the inner one fails"]
    seed["<b>SeedableRng&lt;N&gt;</b><br/>seeded"]
    gen["<b>Generator</b><br/>block"]
    buf["<b>BlockRng</b><br/>draw"]
    utils["<b>utils</b><br/>words and bytes, low first"]
    try --> rng
    try --> unwrap --> rng
    gen --> buf
    buf -. "in a type of your own" .-> try
    utils -. "to write the other methods" .-> try
    seed -. "from_rng, fork" .-> try
    classDef ghost fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class try,seed,gen ghost
    class buf,utils done
```

**The buffer.** `BlockRng` holds one block and an index. The Rust crate keeps the index in the block's first word, which
is free once that word is used. Here it is a field of its own, so that a contract can speak of the block as the
generator made it. To a contract the buffer is the words that are left and the generator, and `draw` says what any
number of words from there are:

```mermaid
flowchart LR
    left["left of the last block<br/>w5 w6"] --> stream
    core["the generator"] -- "block, when none is left" --> b1["w0 w1 w2 w3"] --> stream
    core -- "and the next" --> b2["w0 w1 w2 w3"] --> stream
    stream["<b>draw</b><br/>one row of words"] --> a["next_word<br/>1 word"]
    stream --> b["next_u64_from_u32<br/>2 words, low first"]
    stream --> c["fill_bytes<br/>words_for size len words,<br/>the last one maybe in part"]
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class stream step
    class a,b,c done
```

**Bytes.** `fill_bytes` and `fill_bytes_via_next_word` write whole words while a word fits, and then at most one word
in part, through eight bytes on the stack. The Rust crate does the same with iterators over chunks.

## API

This is version 0.10.1 of the Rust crate, the newest. Version 0.10 renamed much of 0.9, and the names here are the new
ones:

| Before 0.10 | Here, as in 0.10 |
|:--|:--|
| `RngCore`, `TryRngCore` | `Rng`, `TryRng`. The old names are there as deprecated stubs |
| `rng.unwrap_err()` | `UnwrapErr(rng)` |
| `impls::next_u64_via_u32`, `impls::fill_bytes_via_next` | `utils::next_u64_via_u32`, `utils::fill_bytes_via_next_word` |
| `impls::next_u32_via_fill`, `impls::next_u64_via_fill` | `utils::next_word_via_fill` |
| `le::read_u32_into`, `le::read_u64_into` | `utils::read_words` |
| `block::BlockRngCore` | `block::Generator` |
| `BlockRng64` | `BlockRng` over blocks of `u64` |
| `generate_and_set(n)`, `reset()`, `index()` | `reset_and_skip(n)`, `reset_and_skip(0)`, `word_offset()` |

| Part | Available |
|:--|:--|
| Traits | `TryRng`, `Rng`, `TryCryptoRng`, `CryptoRng`, with `Rng` and `CryptoRng` for every generator whose error is `Infallible`, and all four for `&mut R` and `Box<R>` |
| `UnwrapErr<R>` | The wrapper and `re`, with `Debug`, `Default`, `Clone`, `Copy`, `Eq`, `PartialEq`, `Hash` |
| `SeedableRng<N>` | `from_seed`, `seed_from_u64`, `from_rng`, `try_from_rng`, `fork`, `try_fork` |
| `utils` | `next_u64_via_u32`, `fill_bytes_via_next_word`, `next_word_via_fill`, `read_words`, `Word` for `u32` and `u64` |
| `block` | `Generator` with `generate` and `drop`; `BlockRng` with `new`, `reconstruct`, `reset_and_skip`, `word_offset`, `remaining_results`, `next_word`, `next_u64_from_u32`, `fill_bytes`, the field `core`, `Clone` and `Debug` |
| Others | `Infallible`, and the deprecated `RngCore` and `TryRngCore` |

### What is missing

- **`fill_via_u32_chunks`, `fill_via_u64_chunks`, `from_os_rng`, `try_from_os_rng`, `OsRng`.** Version 0.10 of the
  Rust crate removed them, and they aren't here. For a seed from the operating system, fill an array yourself and call
  `from_seed`.
- **`dyn` generators and `?Sized`.** A generator is a type parameter here.
- **One impl for every `DerefMut` type.** Rattle's `&mut` is no `DerefMut`, and an impl for it can't stand beside one
  for all `DerefMut` types. So there are impls for `&mut R` and for `Box<R>`, and none for other pointers.
- **`SeedableRng::Seed`.** The seed is `[u8; N]`, which the Rust crate recommends, and `N` is the trait's parameter:
  `impl SeedableRng<32> for MyRng`.
- **Overriding the provided methods.** `seed_from_u64`, `from_rng`, `try_from_rng`, `fork` and `try_fork` are fixed.
  The Rust crate lets a generator replace them, and asks that a replacement stays reproducible.
- **The bound `core::error::Error` on `TryRng::Error`**, and the error's text in the message of `UnwrapErr`'s panic.
- **A sealed `Word`.** `Word` is open here, with laws that an impl has to prove. Only `u32` and `u64` implement it.
- A `no_std` build.

The port does what the crate's code does, also where its documentation says nothing or something else:

- **`next_u64_from_u32` always panics if a block has one word.** The crate reads the second word of a block that has
  none, and its documentation doesn't name the panic. Here the contract does, and the message says why.
- **`BlockRng::new` panics if a block has no words**, also unnamed there. `reconstruct` gives `None` for such a block.
- **`word_offset` is documented as the words "consumed since the start of the block".** After a block's last word it
  returns 0, as on a new buffer, and not the block's size. Its stated range, below the size, agrees with the code.
- **`Generator::drop` is documented as called when the output buffer is dropped.** It is called when the `BlockRng`
  is.
- **`fill_bytes_via_next_word` leaves the words before an error in the slice.** The documentation says nothing of an
  error. The tests compare the slice with the crate's.

Four things differ from the crate:

- **A `BlockRng` keeps its index beside the block**, so it is one word larger. The crate keeps the index in the block's
  first word. So what `Generator::drop` and a later `generate` find in the buffer differs: there the first word is the
  index, and here it is the word that was generated, or 0 before the first block. A generator that only wipes the
  buffer, or fills all of it, sees no difference.
- **A panic prints nothing.** As Rattle built the programs here, a panic ends the program with an illegal instruction
  and without its message. The messages in the source are other ones than the crate's.
- **`BlockRng`'s `Drop`**, like every drop in Rattle, needs the generator and its block to be droppable types.
- **A generator has to fill the whole block.** The crate's documentation asks for that. Here the contract of
  `generate` demands it, since the new block is a function of the generator's state alone.

Two [RustSec advisories](https://rustsec.org/packages/rand_core.html) name older versions of the crate, and neither
names 0.10.1. RUSTSEC-2019-0035 was a cast of bytes to words at an address that wasn't aligned, in `BlockRng`. There is
no such cast here and no `unsafe` at all, and Rattle proves each program free of undefined behaviour. RUSTSEC-2021-0023
was a wrong check of a length in `le::read_u32_into`, which could leave words of a seed unwritten. Its successor
`read_words` is proved to read every word from its own bytes, and can panic only if the slice has another length than
the words need. That rules out this error in `read_words`. It says nothing of a generator's own `from_seed`.

## Use it with an AI model

[`skills/rand_core-rattle`](skills/rand_core-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, how to write a
generator with its ghost members, what each function promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/rand_core-rattle
/plugin install rand_core-rattle@rand_core-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/rand_core-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Write SplitMix64 as a generator with a contract for its stream, and prove that two generators from the same seed give
> the same first eight bytes.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`rand_core/src`](rand_core/src) | The code, with its contracts |
| [`rand_core/specs`](rand_core/specs) | The definitions, and laws for callers |
| [`rand_core/proofs`](rand_core/proofs) | The proofs, and known values |
| [`example`](example) | A small generator with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them, and [`tests/panics.sh`](tests/panics.sh) for the calls that must panic |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program replays 34,369 calls, and compares each answer with what the Rust crate 0.10.1 gave. The generators
of the test have nothing random about them, so that both sides can be followed by hand.

- **Seeds**: `seed_from_u64` for 49 states, among them 0, 1, 2 ^ 32 and 2 ^ 64 - 1, and seeds of 0, 1, 2, 3, 4, 5, 7,
  8, 12, 16, 31, 32 and 33 bytes; `from_rng`, `try_from_rng`, `fork` and `try_fork`, also from a generator that fails.
- **Helpers**: `fill_bytes_via_next_word` for every length up to 41 bytes, over words of 32 and of 64 bits, with a
  closure that fails at each of its first seven calls or never, and with the slice compared after an error too;
  `next_u64_via_u32` and `next_word_via_fill` with a failure at each call; `read_words` for 0, 1, 2, 3 and 8 words.
- **The buffer**: 1,398 scripts of calls on blocks of 1, 2, 3, 4 and 8 words of 32 bits and of 1, 2 and 5 words of 64
  bits. For each number of used words of a block, from none to all, there is each kind of call: `next_word`,
  `next_u64_from_u32`, `fill_bytes` of every length up to two words and one byte, of a whole block, of a block and a
  byte, of two blocks and most of a word, and of exactly what is left with and without one more byte,
  `reset_and_skip` of every count, and `reconstruct` from what is left, from a whole block and from more. After each
  come `word_offset`, `remaining_results`, the generator's own position, and more calls. Then 60 scripts of 10 to 49
  calls at random for each size.
- **Dropping**: a generator whose `drop` notes its call, behind a buffer that is dropped after 0 to 3 words.
- **Panics**: `tests/panics.sh` makes seven calls that must panic, each in a process of its own, and the oracle checks
  that the Rust crate panics at the same calls, and not at two calls beside them.

The [quickstart](#quickstart) has the commands.

<details>
<summary><b>Forty-four planted bugs: the build refused forty, thirty-five of them for the right reason</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time. A bug
counts only if the build's log shows an open goal of a contract, or a proof that fails over a value. Thirty-five do:

- `seed_from_u64`: a digit of the multiplier is wrong
- a digit of the increment is wrong
- the output's first shift is by 17 bits
- the rotation is taken from the wrong bits
- the output is taken from the state before the step
- a short tail of the seed comes from the end of an output, not from its start
- `from_rng` doesn't draw the seed
- `Rng::next_u64` returns a `u32` of the generator
- `next_u64_via_u32` puts the first word high
- `fill_bytes_via_next_word` leaves a tail that is shorter than a word as it was
- it writes the tail from a word's second byte on
- it calls the closure once more when the bytes end with a whole word
- `read_words` leaves out every second word
- it takes a slice that is too long
- a `u64` is read highest byte first
- a `u32` is written highest byte first
- `UnwrapErr` turns an error into a zero
- `BlockRng::new` counts the zeros of a new buffer as words
- `next_word` skips a word after each
- **block end:** `next_word` makes a new block one word early
- `next_u64_from_u32` has its halves the other way round
- **two words left:** it uses up one word only
- **one word left:** it throws that word away, and takes both halves from the new block
- **one word left:** it uses the new block's first word twice
- **no word left:** it uses up a third word
- `fill_bytes` skips a word after each
- **tail:** it keeps the word that it used in part
- **tail, no word left:** it takes the last word of the new block, not its first
- **whole words:** it takes one word more when the bytes end with a whole word, or when there are none
- `reset_and_skip(0)` keeps the old words
- `reset_and_skip(n)` skips one word more
- `word_offset` gives the block's size for an empty buffer
- `remaining_results` gives one word too few
- **a whole block:** `reconstruct` takes as many words as a block has
- `reconstruct` leaves one word more than it was given

Five more were refused, but not for a reason that counts, since a harmless change might be refused the same way:

- `next_u64_from_u32` with no word left keeps the second word: two branches then set the same index, the build names
  its steps differently, and a proof no longer finds one. The bug with a third word above is its replacement
- `fill_bytes` makes no new block for a tail when none is left: only a goal that an index is in bounds stays open
- `reconstruct` puts the words at the front of the buffer: the steps of the code differ from those a proof names
- `try_from_rng` swallows an error: refused because the error would be lost without being dropped
- `next_word_via_fill` fills the bytes twice: a goal of the contract is open, but the log also has an error about a
  field that isn't there

**The build accepted four**, because a contract says when a call may panic and not that it does, and says nothing of
messages or of dropping:

| Bug | Caught by |
|:--|:--|
| `reset_and_skip(N)` doesn't panic | `tests/panics.sh`: 6 passed, 1 failed |
| `BlockRng::new` over blocks of no words doesn't panic | `tests/panics.sh`: 6 passed, 1 failed |
| `Generator::drop` isn't called | `tests/vector_test`: 4 failed |
| `UnwrapErr` panics with another message | Nothing: a panic prints no message here |

</details>

## Benchmarks

The time of one line of the table, and the lower the better. `Rust` is `rand_core` 0.10.1, compiled by rustc 1.97 with
LTO. Rattle always assumes a processor with AVX2, and the last column lets rustc assume it too. The generator behind
`BlockRng` makes blocks of sixteen numbers that count up, and the one behind the helpers does one multiplication for
each word, so that the time is that of the plumbing.

| Call | What | This crate | Rust | Rust with AVX2 |
|:--|:--|--:|--:|--:|
| `BlockRng::next_word` | 1024 calls | 901 ns | **865 ns** | 1.50 µs |
| `BlockRng::next_u64_from_u32` | 1024 calls | **1.31 µs** | 1.63 µs | 2.12 µs |
| `next_u64_via_u32` | 1024 calls | 3.26 µs | **3.11 µs** | **3.11 µs** |
| `next_word_via_fill` | 1024 calls | **1.54 µs** | **1.54 µs** | **1.54 µs** |
| `BlockRng::fill_bytes` | 7 bytes | **5.38 ns** | 12.1 ns | 11.5 ns |
|  | 32 bytes | 9.74 ns | 10.4 ns | **9.05 ns** |
|  | 1 KiB | 236 ns | 182 ns | **140 ns** |
|  | 1 MiB | 229 µs | 189 µs | **135 µs** |
| `fill_bytes_via_next_word` | 7 bytes | 4.49 ns | **4.17 ns** | **4.16 ns** |
|  | 32 bytes | **5.99 ns** | **5.99 ns** | **6.00 ns** |
|  | 1 KiB | **192 ns** | **192 ns** | **192 ns** |
|  | 1 MiB | **197 µs** | **198 µs** | **197 µs** |
| `seed_from_u64` | 32 bytes | 14.3 ns | 12.1 ns | **9.81 ns** |
| `read_words` | 8 of u32 | **2.24 ns** | 2.69 ns | 2.36 ns |
|  | 4 of u64 | **2.24 ns** | 2.67 ns | 2.35 ns |

These are the best of 27 runs on a shared cloud machine (Intel Xeon at 2.2 GHz), so small differences mean little, and
times within 2% of the best of a row are in bold. `BlockRng::fill_bytes` is the one call where this port is clearly
slower for long slices: 1.3 times as slow as the Rust crate, and 1.7 times when rustc may use AVX2. It writes one word
at a time, where rustc turns the crate's loop over chunks into copies of whole vectors. `seed_from_u64` is 1.2 to 1.5
times as slow. For seven bytes `BlockRng::fill_bytes` is twice as fast, and the other calls take 0.8 to 1.05 times
the time of the Rust crate without AVX2. With AVX2, rustc makes `next_word` and `next_u64_from_u32` slower than
without it, which was not looked into. `bazel run //bench` and `cargo run --release` in `bench/rust` time the same
file, [`bench/src/times.rs`](bench/src/times.rs), over generators that differ only in their ghost members.

## FAQ

### Does a proof here show that my generator is random?

No. It shows which words and bytes come out, given what the generator says that it makes. Whether those are evenly
spread, repeat late or can be predicted is a question about the generator's algorithm, and no contract here speaks of
it. `CryptoRng` is a mark that you set, and nothing checks it.

### Then what is a proof about an interface good for?

Two generators that should give the same output often don't, because of the plumbing: the order of two halves, a word
that is dropped at the end of a block, a seed that is filled another way. Here those rules are fixed, and a program
that uses a generator can be proved against what the generator promises, down to the bytes.

### Where is the generator?

There is none. `example` has a counter, to show the contracts. A real one implements `Generator` or `TryRng`, and says
in the ghost members what it makes.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `rand_core` there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //rand_core:rand_core.dev` is faster than a build and lists the
goals that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/rand_core-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

rand_core-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study,
change and share it. If you distribute a program that contains it, that program has to be under a compatible license,
with its source.

The interface follows [`rand_core`](https://github.com/rust-random/rand_core), copyright (c) 2018-2026 The Rand Project
Developers, which is under the MIT or Apache-2.0 license, as you choose. Its authors have no part in this port.
[THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
