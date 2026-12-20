// Copyright 2026 The rand_core-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times the buffer and the helpers. This file also compiles against the Rust crate `rand_core`, with which it
// compares: see README.md.

use crate::gens::{buffer, Seed32, Steps};
use rand_core::{utils, Rng, SeedableRng};
use std::hint::black_box;
use std::time::Instant;

// `best` is the time of all rounds together.
fn report(name: &str, what: &str, best: u64, rounds: usize) {
    let hundredths = best * 100 / rounds as u64;
    println!("{:<28} {:<10} {:>9}.{:02} ns", name, what, hundredths / 100, hundredths % 100);
}

const RUNS: usize = 9;

fn words() {
    let rounds = 20000;
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let mut rng = buffer(black_box(7));
        let start = Instant::now();
        for _ in 0..rounds {
            let mut sum: u32 = 0;
            for _ in 0..1024 {
                sum = sum.wrapping_add(rng.next_word());
            }
            black_box(sum);
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("BlockRng::next_word", "1024 calls", best, rounds);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let mut rng = buffer(black_box(7));
        let start = Instant::now();
        for _ in 0..rounds {
            let mut sum: u64 = 0;
            for _ in 0..1024 {
                sum = sum.wrapping_add(rng.next_u64_from_u32());
            }
            black_box(sum);
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("BlockRng::next_u64_from_u32", "1024 calls", best, rounds);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let mut rng = Steps { state: black_box(7) };
        let start = Instant::now();
        for _ in 0..rounds {
            let mut sum: u64 = 0;
            for _ in 0..1024 {
                sum = sum.wrapping_add(match utils::next_u64_via_u32(&mut rng) {
                    Ok(value) => value,
                });
            }
            black_box(sum);
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("next_u64_via_u32", "1024 calls", best, rounds);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let mut rng = Steps { state: black_box(7) };
        let start = Instant::now();
        for _ in 0..rounds {
            let mut sum: u64 = 0;
            for _ in 0..1024 {
                sum = sum.wrapping_add(match utils::next_word_via_fill::<u64, Steps>(&mut rng) {
                    Ok(value) => value,
                });
            }
            black_box(sum);
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("next_word_via_fill", "1024 calls", best, rounds);
}

fn fill(what: &str, len: usize, rounds: usize) {
    let mut bytes: Vec<u8> = Vec::new();
    bytes.resize(len, 0);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let mut rng = buffer(black_box(7));
        let start = Instant::now();
        for _ in 0..rounds {
            rng.fill_bytes(black_box(&mut bytes));
            black_box(&bytes);
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("BlockRng::fill_bytes", what, best, rounds);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let mut rng = Steps { state: black_box(7) };
        let start = Instant::now();
        for _ in 0..rounds {
            rng.fill_bytes(black_box(&mut bytes));
            black_box(&bytes);
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("fill_bytes_via_next_word", what, best, rounds);
}

fn seeds() {
    let rounds = 1000000;
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for i in 0..rounds {
            black_box(Seed32::seed_from_u64(black_box(i as u64)).0);
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("seed_from_u64", "32 bytes", best, rounds);

    let bytes = Seed32::seed_from_u64(5).0;
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            let words: [u32; 8] = utils::read_words(black_box(&bytes));
            black_box(words);
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("read_words", "8 of u32", best, rounds);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            let words: [u64; 4] = utils::read_words(black_box(&bytes));
            black_box(words);
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("read_words", "4 of u64", best, rounds);
}

pub fn all() {
    words();
    fill("7 bytes", 7, 1000000);
    fill("32 bytes", 32, 1000000);
    fill("1 KiB", 1024, 100000);
    fill("1 MiB", 1048576, 100);
    seeds();
}
