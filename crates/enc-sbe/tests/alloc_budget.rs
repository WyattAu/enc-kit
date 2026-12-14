//! Allocation budget for the SBE header frame round-trip
//! (measurement standard MS-4, audit 2026-12-09 wave 2).
//!
//! Installs alloc-kit's counting allocator, runs header encode/decode in
//! a loop, and enforces the committed `tests/alloc.budget` ceiling. The
//! frame layer's contract is zero allocation; the budget makes a
//! regression fail CI with measured numbers instead of a vibe.

// Budget-file reads need a preopened dir, which the wasmtime runner has none
// of (io-lanes 2026-12-13): native-only.
#![cfg(not(target_family = "wasm"))]
#![forbid(unsafe_code)]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use alloc_kit::{load_budget_file, reset, snapshot, Budget};
use enc_fixed::Endianness;
use enc_sbe::{SbeHeader, HEADER_LEN};

#[global_allocator]
static TRACKING: alloc_kit::Tracking = alloc_kit::Tracking;

/// Iterations of the frame round-trip inside the measured window.
const ITERS: usize = 1_000;

fn budget(name: &str) -> Budget {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/alloc.budget");
    load_budget_file(&path)
        .expect("tests/alloc.budget parses")
        .into_iter()
        .find_map(|(n, b)| (n == name).then_some(b))
        .expect("budget entry exists")
}

#[test]
fn sbe_header_roundtrip_alloc_budget() {
    let header = SbeHeader {
        block_length: 8,
        template_id: 7,
        schema_id: 3,
        version: 1,
    };
    let mut buf = [0_u8; HEADER_LEN];

    reset();
    for _ in 0..ITERS {
        header
            .encode(&mut buf, 0, Endianness::Little)
            .expect("header fits");
        let decoded = SbeHeader::decode(&buf, 0, Endianness::Little).expect("header decodes");
        std::hint::black_box(decoded);
    }
    let measured = snapshot();

    println!(
        "MEASURED sbe-header-roundtrip: allocs={} live_bytes={}",
        measured.total_allocs, measured.live_bytes
    );
    budget("sbe-header-roundtrip")
        .check("sbe-header-roundtrip", measured)
        .expect("sbe-header-roundtrip within budget");
}
