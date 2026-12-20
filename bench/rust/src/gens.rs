// Copyright 2026 The rand_core-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The generators that bench/src/times.rs times, for the Rust crate. See bench/src/gens.rt.

use rand_core::block::{BlockRng, Generator};
use rand_core::{utils, SeedableRng, TryRng};
use std::convert::Infallible;

/// Blocks of sixteen numbers that count up, so that the time is that of the buffer.
pub struct Count16 {
    at: u32,
}

impl Generator for Count16 {
    type Output = [u32; 16];

    #[inline]
    fn generate(&mut self, output: &mut [u32; 16]) {
        let a = self.at;
        *output = [
            a,
            a.wrapping_add(1),
            a.wrapping_add(2),
            a.wrapping_add(3),
            a.wrapping_add(4),
            a.wrapping_add(5),
            a.wrapping_add(6),
            a.wrapping_add(7),
            a.wrapping_add(8),
            a.wrapping_add(9),
            a.wrapping_add(10),
            a.wrapping_add(11),
            a.wrapping_add(12),
            a.wrapping_add(13),
            a.wrapping_add(14),
            a.wrapping_add(15),
        ];
        self.at = a.wrapping_add(16);
    }
}

pub fn buffer(at: u32) -> BlockRng<Count16> {
    BlockRng::new(Count16 { at })
}

/// A generator of words: one multiplication and one addition for each.
pub struct Steps {
    pub state: u64,
}

impl TryRng for Steps {
    type Error = Infallible;

    #[inline]
    fn try_next_u32(&mut self) -> Result<u32, Infallible> {
        self.state = self.state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        Ok((self.state >> 32) as u32)
    }

    #[inline]
    fn try_next_u64(&mut self) -> Result<u64, Infallible> {
        self.state = self.state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        Ok(self.state)
    }

    #[inline]
    fn try_fill_bytes(&mut self, dst: &mut [u8]) -> Result<(), Infallible> {
        match utils::fill_bytes_via_next_word(dst, || self.try_next_u64()) {
            Ok(()) => Ok(()),
        }
    }
}

/// A "generator" that is its seed of 32 bytes.
pub struct Seed32(pub [u8; 32]);

impl SeedableRng for Seed32 {
    type Seed = [u8; 32];

    #[inline]
    fn from_seed(seed: [u8; 32]) -> Seed32 {
        Seed32(seed)
    }
}
