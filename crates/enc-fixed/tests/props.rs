//! Differential properties: optimized forms vs the forever-oracle, and
//! round-trips across every boundary position.

// proptest is native-only (rusty-fork -> wait-timeout does not compile for
// wasm, io-lanes 2026-12-13); the unit tests still run under wasmtime.
#![cfg(not(target_family = "wasm"))]
#![forbid(unsafe_code)]
// Tests are not hot paths: they may panic on failure.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
#![allow(clippy::cast_possible_truncation)]

use enc_fixed::oracle::{naive_read_u16, naive_read_u32, naive_read_u64, naive_write_u16};
use enc_fixed::{read_u16, read_u32, read_u64, write_u16, write_u64, Endianness};
use proptest::prelude::*;

fn both() -> [Endianness; 2] {
    [Endianness::Little, Endianness::Big]
}

/// Read agrees with the byte-loop oracle on every offset of a random
/// buffer, in both byte orders, `None` cases included.
#[test]
fn reads_match_oracle_everywhere() {
    proptest!(|(seed in any::<u64>(), len in 1usize..=64usize)| {
        let mut rng_state = seed;
        let mut next = || {
            // xorshift64* is enough for a test buffer
            rng_state ^= rng_state << 13;
            rng_state ^= rng_state >> 7;
            rng_state ^= rng_state << 17;
            rng_state
        };
        let buf: Vec<u8> = (0..len).map(|_| (next() & 0xFF) as u8).collect();
        for e in both() {
            for off in 0..=(len + 2) {
                assert_eq!(read_u16(&buf, off, e), naive_read_u16(&buf, off, e), "u16 off {off} len {len}");
                assert_eq!(read_u32(&buf, off, e), naive_read_u32(&buf, off, e), "u32 off {off} len {len}");
                assert_eq!(read_u64(&buf, off, e), naive_read_u64(&buf, off, e), "u64 off {off} len {len}");
            }
        }
    });
}

/// Write-then-read round-trips every value at every in-bounds offset, in
/// both byte orders; failed writes change nothing.
#[test]
fn write_read_roundtrip_at_every_offset() {
    proptest!(|(v in any::<u64>(), len in 8usize..=32usize)| {
        for e in both() {
            for off in 0..=(len - 8) {
                // fresh buffer per offset: earlier writes would clobber
                // the sentinel this check relies on
                let mut buf = vec![0xAA; len];
                assert_eq!(write_u64(&mut buf, off, v, e), Some(()), "in-bounds write at {off}");
                assert_eq!(read_u64(&buf, off, e), Some(v), "roundtrip at {off}");
                // the untouched prefix and suffix keep their sentinel
                assert!(buf.get(..off).is_some_and(|p| p.iter().all(|&b| b == 0xAA)), "prefix untouched at {off}");
                assert!(buf.get(off + 8..).is_some_and(|s| s.iter().all(|&b| b == 0xAA)), "suffix untouched at {off}");
            }
            for off in (len.saturating_sub(7))..=(len + 2) {
                let mut buf = vec![0xAA; len];
                let before = buf.clone();
                assert_eq!(write_u64(&mut buf, off, v, e), None, "out-of-bounds at {off}");
                assert_eq!(buf, before, "failed write must not touch the buffer");
            }
        }
    });
}

/// The oracle's write matches the optimized write bit-for-bit, including
/// the bounds-refusal cases.
#[test]
fn write_matches_oracle() {
    proptest!(|(v in any::<u16>(), len in 0usize..=8usize)| {
        for e in both() {
            for off in 0..=(len + 2) {
                let mut a = vec![0u8; len];
                let mut b = vec![0u8; len];
                let got = write_u16(&mut a, off, v, e);
                let want = naive_write_u16(&mut b, off, v, e);
                assert_eq!(got.is_some(), want.is_some(), "u16 write bounds at {off}/{len}");
                assert_eq!(a, b, "u16 write bytes at {off}/{len}");
            }
        }
    });
}

/// Byte order is load-bearing: the two orders disagree on any
/// multibyte value with distinct bytes (the property that makes the
/// per-call endianness argument meaningful).
#[test]
fn endianness_is_load_bearing() {
    let buf = [0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08];
    let le16 = read_u16(&buf, 0, Endianness::Little).expect("in bounds");
    let be16 = read_u16(&buf, 0, Endianness::Big).expect("in bounds");
    assert_ne!(le16, be16, "orders must disagree at width 2");
    let le32 = read_u32(&buf, 0, Endianness::Little).expect("in bounds");
    let be32 = read_u32(&buf, 0, Endianness::Big).expect("in bounds");
    assert_ne!(le32, be32, "orders must disagree at width 4");
    let le64 = read_u64(&buf, 0, Endianness::Little).expect("in bounds");
    let be64 = read_u64(&buf, 0, Endianness::Big).expect("in bounds");
    assert_ne!(le64, be64, "orders must disagree at width 8");
}
