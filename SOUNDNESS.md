# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

A proof here is about **which words and bytes come out of a given stream**. It is never about how good the stream is.

**A generator says what it gives.** `TryRng` has four ghost members, in which an impl states which value each method
may return from a state and which state follows. The contracts of `Rng`, `UnwrapErr`, `&mut R` and `Box<R>` pass
exactly that on. The traits are in [`rand_core/src/lib.rt`](rand_core/src/lib.rt).

**`seed_from_u64` makes exactly the seed of the definition.** That is `seed N state` in
[`rand_core/specs/Lib.antt`](rand_core/specs/Lib.antt): the bytes of PCG32's outputs after `state`, cut to `N` bytes.

**The helpers give exactly the words and bytes that the definitions say**, with the low word or byte first, and with
one more word for a tail that is shorter than a word.

**`BlockRng` gives the words of its blocks in order.** After any calls of `next_word`, `next_u64_from_u32` and
`fill_bytes`, each result is `draw` of the words that were left and of the blocks that the generator makes: no whole
word is skipped or given twice, and no block is made before one of its words is needed. The rules at a block's end are
part of that definition, and the [README](README.md#the-rules-at-a-blocks-end) lists them.

**Each panic has a contract that names when it can happen**, and every call ends.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate here has an `unsafe` block or calls foreign code, sets `proved = False`, lists modules as `unproved` or adds
  an axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Is a generator's output random, or hard to predict? | Nothing, and nothing can be said here: the library is an interface. `CryptoRng` and `TryCryptoRng` are marks that an impl's author sets |
| Does a contract say that a call panics? | No. `panics_only_if` says when a panic is possible, not that it happens. `tests/panics.sh` runs seven calls that must panic |
| What is in `dst` after `fill_bytes_via_next_word` returns an error? | No contract. The tests compare it with the Rust crate: the whole words before the error are written |
| What does a generic call do if a method of your generator panics? | The panic passes through. The contracts call that `bounds-panic` |
| Is `Generator::drop` called when a `BlockRng` is dropped? | No contract says so. A test checks it, after 0 to 3 words |
| What does `Debug` print? | Nothing is proved or tested |
| Is a seed, a buffer or a generator wiped from memory? | No. A generator's own `drop` may wipe the buffer |
| Does it behave as the Rust crate does? | 34,369 answers are the same, and 7 calls panic in both. The contracts say nothing of the crate |
| Is it fast? Does the time depend on the data? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definitions.** They are about 100 lines, in [`rand_core/specs/Lib.antt`](rand_core/specs/Lib.antt).
  [`rand_core/proofs/Examples.antt`](rand_core/proofs/Examples.antt) has known values that the proof checker computes
  from them, two of which the Rust crate's own tests and documentation expect.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **What an impl says of itself.** A generator of yours fills in the ghost members. If it says `⊤`, as the generators
  of the tests do for their words, then a proof about its output says nothing.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions of Rattle**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The last check used Bazel's disk cache from earlier builds.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
