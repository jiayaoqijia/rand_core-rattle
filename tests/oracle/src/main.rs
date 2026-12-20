// Copyright 2026 The rand_core-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Writes the file that tests/vector_test replays, with what the Rust crate `rand_core` gives.
//
// Each line is a case: numbers with a space between them, the first of which says what the case is. The numbers
// that the crate gave stand last. The generators here have nothing random about them, and tests/vector_test has
// the same ones.
//
//   1 N state            seed_from_u64 for a seed of N bytes: the seed
//   2 N state            from_rng: the seed, then the next u32 of the generator that gave it
//   3 N state left       try_from_rng from a generator that fails at its call number `left`: 1 and the seed, or
//                        0 and the error
//   4 state              fork: the child's next u64, then the parent's
//   5 state left         try_fork: 1 and those two, or 0 and the error
//   6 state left         next_u64_via_u32: 1, the value and the next u32, or 0 and the error
//   7 bits len state left   fill_bytes_via_next_word over words of `bits` bits, into `len` bytes that were 170: 1
//                        or 0, the bytes afterwards, then the error or the next u32
//   8 bits state left    next_word_via_fill: 1 and the word, or 0 and the error
//   9 bits N state       read_words of the first bytes of the generator: the N words
//   10 state             UnwrapErr: next_u32, next_u64, then five bytes
//   11 state             the same through a `&mut` to the generator
//   20 bits N state      a new BlockRng over blocks of N words. The lines up to the next 20 are calls on it:
//   21                   next_word: the word
//   22                   next_u64_from_u32: the value
//   23 len               fill_bytes: the bytes
//   24                   word_offset: the offset
//   25                   remaining_results: how many, then the words
//   26 n                 reset_and_skip
//   27                   reconstruct from the core and what remaining_results gives, and go on with that: 1
//   28 more              reconstruct from N + more words: 0, since there is none
//   29                   the number at which the core is
//   30 words             a buffer over a generator whose `drop` notes its call, dropped after `words` calls of
//                        next_word: 102, or 0 if `drop` wasn't called
//
// Before it writes anything, it checks the two panics that the crate's documentation doesn't name.

use rand_core::block::{BlockRng, Generator};
use rand_core::{utils, Rng, SeedableRng, TryRng, UnwrapErr};
use std::fmt::Write as _;

const STEP: u64 = 6364136223846793005;
const ADD: u64 = 1442695040888963407;

/// A generator of words and bytes that fails at its call number `left`, counted from 1; never if that is 0.
#[derive(Clone, Copy)]
struct Steps {
    state: u64,
    left: u64,
}

#[derive(Debug)]
struct Fault(u64);

impl core::fmt::Display for Fault {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "fault {}", self.0)
    }
}

impl core::error::Error for Fault {}

impl Steps {
    fn step(&mut self) -> u64 {
        self.state = self.state.wrapping_mul(STEP).wrapping_add(ADD);
        self.state
    }

    fn check(&mut self) -> Result<(), Fault> {
        if self.left == 1 {
            return Err(Fault(self.state % 1000));
        }
        if self.left > 1 {
            self.left -= 1;
        }
        Ok(())
    }
}

impl TryRng for Steps {
    type Error = Fault;

    fn try_next_u32(&mut self) -> Result<u32, Fault> {
        self.check()?;
        Ok((self.step() >> 32) as u32)
    }

    fn try_next_u64(&mut self) -> Result<u64, Fault> {
        self.check()?;
        let state = self.step();
        Ok(state ^ (state >> 31))
    }

    fn try_fill_bytes(&mut self, dst: &mut [u8]) -> Result<(), Fault> {
        self.check()?;
        for byte in dst.iter_mut() {
            *byte = (self.step() >> 56) as u8;
        }
        Ok(())
    }
}

/// The same generator, which can't fail.
struct Sure(Steps);

impl TryRng for Sure {
    type Error = core::convert::Infallible;

    fn try_next_u32(&mut self) -> Result<u32, Self::Error> {
        Ok((self.0.step() >> 32) as u32)
    }

    fn try_next_u64(&mut self) -> Result<u64, Self::Error> {
        let state = self.0.step();
        Ok(state ^ (state >> 31))
    }

    fn try_fill_bytes(&mut self, dst: &mut [u8]) -> Result<(), Self::Error> {
        for byte in dst.iter_mut() {
            *byte = (self.0.step() >> 56) as u8;
        }
        Ok(())
    }
}

impl SeedableRng for Sure {
    type Seed = [u8; 8];

    fn from_seed(seed: [u8; 8]) -> Self {
        Sure(Steps { state: u64::from_le_bytes(seed), left: 0 })
    }
}

impl SeedableRng for Steps {
    type Seed = [u8; 8];

    fn from_seed(seed: [u8; 8]) -> Self {
        Steps { state: u64::from_le_bytes(seed), left: 0 }
    }
}

/// A "generator" that is its seed.
struct SeedOf<const N: usize>([u8; N]);

impl<const N: usize> SeedableRng for SeedOf<N>
where
    [u8; N]: Default,
{
    type Seed = [u8; N];

    fn from_seed(seed: [u8; N]) -> Self {
        SeedOf(seed)
    }
}

/// For the sizes of which Rust has no default array.
struct Seed33([u8; 33]);
struct Wide33([u8; 33]);
impl Default for Wide33 {
    fn default() -> Self {
        Wide33([0; 33])
    }
}
impl AsRef<[u8]> for Wide33 {
    fn as_ref(&self) -> &[u8] {
        &self.0
    }
}
impl AsMut<[u8]> for Wide33 {
    fn as_mut(&mut self) -> &mut [u8] {
        &mut self.0
    }
}
impl Clone for Wide33 {
    fn clone(&self) -> Self {
        Wide33(self.0)
    }
}
impl SeedableRng for Seed33 {
    type Seed = Wide33;

    fn from_seed(seed: Wide33) -> Self {
        Seed33(seed.0)
    }
}

/// Blocks of the numbers `mix (at + i)`: one row of numbers, cut into blocks of N.
#[derive(Clone, Copy)]
struct Row32<const N: usize> {
    at: u32,
}

impl<const N: usize> Generator for Row32<N> {
    type Output = [u32; N];

    fn generate(&mut self, output: &mut [u32; N]) {
        for (i, word) in output.iter_mut().enumerate() {
            *word = self.at.wrapping_add(i as u32).wrapping_mul(2654435761);
        }
        self.at = self.at.wrapping_add(N as u32);
    }
}

#[derive(Clone, Copy)]
struct Row64<const N: usize> {
    at: u64,
}

impl<const N: usize> Generator for Row64<N> {
    type Output = [u64; N];

    fn generate(&mut self, output: &mut [u64; N]) {
        for (i, word) in output.iter_mut().enumerate() {
            *word = self.at.wrapping_add(i as u64).wrapping_mul(0x9E3779B97F4A7C15);
        }
        self.at = self.at.wrapping_add(N as u64);
    }
}

/// Blocks of the two words 41 and 42. Its `drop` notes that it was called, with a buffer of two words. It doesn't
/// look at the words: the Rust crate keeps its index in the first one, and this library doesn't.
struct Noting {
    seen: std::rc::Rc<std::cell::Cell<u64>>,
}

impl Generator for Noting {
    type Output = [u32; 2];

    fn generate(&mut self, output: &mut [u32; 2]) {
        *output = [41, 42];
    }

    fn drop(&mut self, output: &mut [u32; 2]) {
        self.seen.set(100 + output.len() as u64);
    }
}

fn drops(script: &mut Script) {
    for words in 0..4u64 {
        let seen = std::rc::Rc::new(std::cell::Cell::new(0));
        {
            let mut rng = BlockRng::new(Noting { seen: seen.clone() });
            for _ in 0..words {
                rng.next_word();
            }
            // Nothing was noted while the buffer is there.
            assert!(seen.get() == 0);
        }
        script.line(&[30, words, seen.get()]);
    }
}

struct Script {
    out: String,
    state: u64,
}

impl Script {
    fn pick(&mut self, below: u64) -> u64 {
        self.state = self.state.wrapping_mul(STEP).wrapping_add(ADD);
        (self.state >> 33) % below
    }

    fn line(&mut self, numbers: &[u64]) {
        let mut first = true;
        for n in numbers {
            if !first {
                self.out.push(' ');
            }
            first = false;
            write!(self.out, "{}", n).unwrap();
        }
        self.out.push('\n');
    }
}

fn seed_case<const N: usize>(script: &mut Script, state: u64, left: u64)
where
    [u8; N]: Default,
{
    let mut line = vec![1, N as u64, state];
    line.extend(SeedOf::<N>::seed_from_u64(state).0.iter().map(|b| *b as u64));
    script.line(&line);

    let mut rng = Sure(Steps { state, left: 0 });
    let made = SeedOf::<N>::from_rng(&mut rng);
    let mut line = vec![2, N as u64, state];
    line.extend(made.0.iter().map(|b| *b as u64));
    line.push(rng.next_u32() as u64);
    script.line(&line);

    let mut rng = Steps { state, left };
    let mut line = vec![3, N as u64, state, left];
    match SeedOf::<N>::try_from_rng(&mut rng) {
        Ok(made) => {
            line.push(1);
            line.extend(made.0.iter().map(|b| *b as u64));
        }
        Err(Fault(code)) => line.extend([0, code]),
    }
    script.line(&line);
}

fn seeds(script: &mut Script) {
    let mut states: Vec<u64> = vec![0, 1, 2, 3, 0xFFFF_FFFF, 1 << 32, u64::MAX, u64::MAX - 1, 1 << 63];
    for _ in 0..40 {
        let high = script.pick(1 << 31);
        states.push((high << 33) ^ script.pick(1 << 31) ^ (script.pick(4) << 62));
    }
    for (i, state) in states.iter().enumerate() {
        let left = (i % 3) as u64;
        seed_case::<0>(script, *state, left);
        seed_case::<1>(script, *state, left);
        seed_case::<2>(script, *state, left);
        seed_case::<3>(script, *state, left);
        seed_case::<4>(script, *state, left);
        seed_case::<5>(script, *state, left);
        seed_case::<7>(script, *state, left);
        seed_case::<8>(script, *state, left);
        seed_case::<12>(script, *state, left);
        seed_case::<16>(script, *state, left);
        seed_case::<31>(script, *state, left);
        seed_case::<32>(script, *state, left);
        let mut line = vec![1, 33, *state];
        line.extend(Seed33::seed_from_u64(*state).0.iter().map(|b| *b as u64));
        script.line(&line);

        let mut parent = Sure(Steps { state: *state, left: 0 });
        let mut child = parent.fork();
        script.line(&[4, *state, child.next_u64(), parent.next_u64()]);

        for left in 0..3 {
            let mut parent = Steps { state: *state, left };
            match parent.try_fork() {
                Ok(mut child) => {
                    let first = child.try_next_u64().unwrap();
                    parent.left = 0;
                    script.line(&[5, *state, left, 1, first, parent.try_next_u64().unwrap()]);
                }
                Err(Fault(code)) => script.line(&[5, *state, left, 0, code]),
            }

            let mut rng = Steps { state: *state, left };
            match utils::next_u64_via_u32(&mut rng) {
                Ok(value) => {
                    rng.left = 0;
                    script.line(&[6, *state, left, 1, value, rng.try_next_u32().unwrap() as u64]);
                }
                Err(Fault(code)) => script.line(&[6, *state, left, 0, code]),
            }

            let mut rng = Steps { state: *state, left };
            match utils::next_word_via_fill::<u32, _>(&mut rng) {
                Ok(value) => script.line(&[8, 32, *state, left, 1, value as u64]),
                Err(Fault(code)) => script.line(&[8, 32, *state, left, 0, code]),
            }
            let mut rng = Steps { state: *state, left };
            match utils::next_word_via_fill::<u64, _>(&mut rng) {
                Ok(value) => script.line(&[8, 64, *state, left, 1, value]),
                Err(Fault(code)) => script.line(&[8, 64, *state, left, 0, code]),
            }
        }

        let mut rng = UnwrapErr(Steps { state: *state, left: 0 });
        let mut line = vec![10, *state, rng.next_u32() as u64, rng.next_u64()];
        let mut bytes = [0u8; 5];
        rng.fill_bytes(&mut bytes);
        line.extend(bytes.iter().map(|b| *b as u64));
        script.line(&line);

        let mut inner = Sure(Steps { state: *state, left: 0 });
        let rng = &mut inner;
        let mut line = vec![11, *state, rng.next_u32() as u64, rng.next_u64()];
        rng.fill_bytes(&mut bytes);
        line.extend(bytes.iter().map(|b| *b as u64));
        script.line(&line);
    }
}

fn fills(script: &mut Script) {
    for len in 0..42u64 {
        for left in 0..8u64 {
            let state = script.pick(1 << 31) * 0x1_0000_0001 + len;
            for bits in [32u64, 64] {
                let mut rng = Steps { state, left };
                let mut dst = vec![170u8; len as usize];
                let result = if bits == 32 {
                    utils::fill_bytes_via_next_word(&mut dst, || rng.try_next_u32())
                } else {
                    utils::fill_bytes_via_next_word(&mut dst, || rng.try_next_u64())
                };
                let mut line = vec![7, bits, len, state, left, result.is_ok() as u64];
                line.extend(dst.iter().map(|b| *b as u64));
                match result {
                    Ok(()) => {
                        rng.left = 0;
                        line.push(rng.try_next_u32().unwrap() as u64);
                    }
                    Err(Fault(code)) => line.push(code),
                }
                script.line(&line);
            }
        }
    }
}

fn read_case<const N: usize>(script: &mut Script, state: u64) {
    let mut rng = Sure(Steps { state, left: 0 });
    let mut bytes = vec![0u8; 8 * N];
    rng.fill_bytes(&mut bytes);
    let words: [u32; N] = utils::read_words(&bytes[..4 * N]);
    let mut line = vec![9, 32, N as u64, state];
    line.extend(words.iter().map(|w| *w as u64));
    script.line(&line);
    let words: [u64; N] = utils::read_words(&bytes);
    let mut line = vec![9, 64, N as u64, state];
    line.extend(words.iter());
    script.line(&line);
}

fn reads(script: &mut Script) {
    for _ in 0..30 {
        let state = script.pick(1 << 31) * 0x2_0000_0003;
        read_case::<0>(script, state);
        read_case::<1>(script, state);
        read_case::<2>(script, state);
        read_case::<3>(script, state);
        read_case::<8>(script, state);
    }
}

/// What a script of calls does to one buffer. `call` is one of the numbers above, with its argument.
macro_rules! block_calls {
    ($name:ident, $core:ident, $word:ty, $wide:expr) => {
        fn $name<const N: usize>(script: &mut Script, at: u64, calls: &[(u64, u64)]) {
            let bits = 8 * core::mem::size_of::<$word>() as u64;
            script.line(&[20, bits, N as u64, at]);
            let mut rng = BlockRng::new($core::<N> { at: at as $word });
            for (call, with) in calls {
                match call {
                    21 => {
                        let word = rng.next_word();
                        script.line(&[21, word as u64]);
                    }
                    22 => {
                        let wide: Option<u64> = $wide(&mut rng);
                        if let Some(value) = wide {
                            script.line(&[22, value]);
                        }
                    }
                    23 => {
                        let mut bytes = vec![0u8; *with as usize];
                        rng.fill_bytes(&mut bytes);
                        let mut line = vec![23, *with];
                        line.extend(bytes.iter().map(|b| *b as u64));
                        script.line(&line);
                    }
                    24 => script.line(&[24, rng.word_offset() as u64]),
                    25 => {
                        let left = rng.remaining_results();
                        let mut line = vec![25, left.len() as u64];
                        line.extend(left.iter().map(|w| *w as u64));
                        script.line(&line);
                    }
                    26 => {
                        if *with < N as u64 {
                            rng.reset_and_skip(*with as usize);
                            script.line(&[26, *with]);
                        }
                    }
                    27 => {
                        let left = rng.remaining_results().to_vec();
                        let core = rng.core;
                        rng = BlockRng::reconstruct(core, &left).unwrap();
                        script.line(&[27, 1]);
                    }
                    28 => {
                        let long = vec![0 as $word; N + *with as usize];
                        let made = BlockRng::<$core<N>>::reconstruct(rng.core, &long);
                        script.line(&[28, *with, made.is_some() as u64]);
                    }
                    _ => script.line(&[29, rng.core.at as u64]),
                }
            }
        }
    };
}

fn wide32<const N: usize>(rng: &mut BlockRng<Row32<N>>) -> Option<u64> {
    if N < 2 {
        return None;
    }
    Some(rng.next_u64_from_u32())
}

fn wide64<const N: usize>(_: &mut BlockRng<Row64<N>>) -> Option<u64> {
    None
}

block_calls!(calls32, Row32, u32, wide32);
block_calls!(calls64, Row64, u64, wide64);

/// The scripts for blocks of N words of `size` bytes: first each rule at a block's end, then calls at random.
fn scripts(script: &mut Script, n: u64, size: u64) -> Vec<Vec<(u64, u64)>> {
    let look = [(24, 0), (25, 0), (29, 0)];
    let mut all = Vec::new();
    // After `used` words of a block: each call, then what is left.
    for used in 0..=n {
        let mut first: Vec<(u64, u64)> = vec![(24, 0), (25, 0)];
        first.extend((0..used).map(|_| (21, 0)));
        first.extend(look);
        let mut ends: Vec<Vec<(u64, u64)>> =
            vec![vec![(21, 0)], vec![(22, 0)], vec![(27, 0)], vec![(28, 0)], vec![(28, 3)]];
        for len in 0..=(2 * size + 1) {
            ends.push(vec![(23, len)]);
        }
        ends.push(vec![(23, n * size)]);
        ends.push(vec![(23, n * size + 1)]);
        ends.push(vec![(23, 2 * n * size + size - 1)]);
        ends.push(vec![(23, (n - used) * size)]);
        ends.push(vec![(23, (n - used) * size + 1)]);
        for skip in 0..n {
            ends.push(vec![(26, skip)]);
        }
        for end in ends {
            let mut calls = first.clone();
            calls.extend(end);
            calls.extend(look);
            calls.extend([(21, 0), (22, 0), (23, 3), (21, 0)]);
            calls.extend(look);
            all.push(calls);
        }
    }
    for _ in 0..60 {
        let mut calls = Vec::new();
        for _ in 0..(10 + script.pick(40)) {
            let call = match script.pick(16) {
                0..=3 => (21, 0),
                4..=6 => (22, 0),
                7..=9 => (23, script.pick(3 * size + 2)),
                10 => (23, script.pick(3 * n * size)),
                11 => (24, 0),
                12 => (25, 0),
                13 => (26, script.pick(n)),
                14 => (27, 0),
                _ => (29, 0),
            };
            calls.push(call);
        }
        calls.extend(look);
        all.push(calls);
    }
    all
}

fn blocks(script: &mut Script) {
    macro_rules! size {
        ($calls:ident, $n:expr, $size:expr) => {
            for calls in scripts(script, $n, $size) {
                let at = if script.pick(4) == 0 { u64::MAX - script.pick(40) } else { script.pick(1 << 31) };
                $calls::<$n>(script, at, &calls);
            }
        };
    }
    size!(calls32, 1, 4);
    size!(calls32, 2, 4);
    size!(calls32, 3, 4);
    size!(calls32, 4, 4);
    size!(calls32, 8, 4);
    size!(calls64, 1, 8);
    size!(calls64, 2, 8);
    size!(calls64, 5, 8);
}

/// Whether a call panics. The message of the panic goes to the standard error, once for each.
fn panics(call: impl FnOnce() + std::panic::UnwindSafe) -> bool {
    std::panic::catch_unwind(call).is_err()
}

fn main() {
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("name the file to write");
            std::process::exit(2);
        }
    };

    // What the crate's documentation doesn't say, and this library's contracts do.
    std::panic::set_hook(Box::new(|_| {}));
    let mut wrong = 0;
    for used in 0..3 {
        // With blocks of one word, `next_u64_from_u32` panics whatever was used.
        if !panics(move || {
            let mut rng = BlockRng::new(Row32::<1> { at: 5 });
            for _ in 0..used {
                rng.next_word();
            }
            rng.next_u64_from_u32();
        }) {
            wrong += 1;
        }
    }
    // With blocks of no words, `new` panics.
    if !panics(|| {
        BlockRng::new(Row32::<0> { at: 5 });
    }) {
        wrong += 1;
    }
    // `reset_and_skip` panics from N on, and not for 0.
    if !panics(|| BlockRng::new(Row32::<4> { at: 5 }).reset_and_skip(4)) {
        wrong += 1;
    }
    if panics(|| BlockRng::new(Row32::<4> { at: 5 }).reset_and_skip(3)) {
        wrong += 1;
    }
    if panics(|| BlockRng::new(Row32::<1> { at: 5 }).reset_and_skip(0)) {
        wrong += 1;
    }
    // `read_words` panics unless the bytes are exactly those of the words.
    if !panics(|| {
        let _: [u32; 2] = utils::read_words(&[0u8; 7]);
    }) {
        wrong += 1;
    }
    if !panics(|| {
        let _: [u64; 1] = utils::read_words(&[0u8; 9]);
    }) {
        wrong += 1;
    }
    // `UnwrapErr` panics when the generator fails.
    if !panics(|| {
        UnwrapErr(Steps { state: 1, left: 1 }).next_u32();
    }) {
        wrong += 1;
    }
    let _ = std::panic::take_hook();
    if wrong != 0 {
        println!("oracle: {} of the crate's panics are not as this library's contracts say", wrong);
        std::process::exit(1);
    }

    let mut script = Script { out: String::new(), state: 20261221 };
    seeds(&mut script);
    fills(&mut script);
    reads(&mut script);
    drops(&mut script);
    blocks(&mut script);
    let lines = script.out.lines().count();
    std::fs::write(&path, script.out).unwrap();
    println!("oracle: {} lines in {}, and the crate panics where the contracts say", lines, path);
}
