//! Deterministic counter benchmarks (ADR-0022): iai gates regressions,
//! criterion-style wall clock does not.
#![allow(clippy::cast_possible_truncation, clippy::cast_precision_loss)]
#![allow(clippy::cast_sign_loss, clippy::cast_possible_wrap)]
// the bench fixture's offsets are static and in bounds by construction
#![allow(clippy::unwrap_used, clippy::expect_used)]
// the group macro generates undocumented pub items; bench target only
#![allow(missing_docs)]

use enc_fixed::{read_u64, write_u64, Endianness};
use iai_callgrind::{black_box, library_benchmark, library_benchmark_group, main};

/// Fixed 4096-byte hostile-style buffer, built by iterator chain (no RNG).
fn buffer() -> Vec<u8> {
    (0..4096u32).map(|i| (i * 7) as u8).collect()
}

#[library_benchmark]
#[benches::fixed(buffer())]
fn bench_read_u64(buf: Vec<u8>) -> u64 {
    read_u64(black_box(&buf), 1024, Endianness::Little).expect("offset 1024 + 8 <= 4096")
}

#[library_benchmark]
#[benches::fixed(buffer())]
fn bench_read_u64_be(buf: Vec<u8>) -> u64 {
    read_u64(black_box(&buf), 1024, Endianness::Big).expect("offset in bounds")
}

#[library_benchmark]
#[benches::fixed(buffer())]
fn bench_write_u64(mut buf: Vec<u8>) {
    write_u64(
        black_box(&mut buf),
        1024,
        0x0102_0304_0506_0708,
        Endianness::Little,
    )
    .expect("offset in bounds");
}

library_benchmark_group!(
    name = bench_fixed;
    benchmarks = bench_read_u64, bench_read_u64_be, bench_write_u64
);
main!(library_benchmark_groups = bench_fixed);
