//! Kani verification harnesses (A3 proof tier, model checking).
//!
//! The crate's hostile-buffer contract — `Option`-returning bounds,
//! never a panic; exact byte-order round-trips; all-or-nothing writes;
//! oracle parity — checked EXHAUSTIVELY over symbolic inputs, which
//! property tests only sample. Run with `cargo kani` from the crate
//! directory; results are recorded in REQUIREMENTS.md.
//!
//! Properties:
//! - P1 round-trip: `write_*` then `read_*` at the same (off, order)
//!   returns the value exactly — no loss for any representable value,
//!   both endiannesses (SPEC.md: byte order is a per-call argument).
//! - P2 totality: reads never panic for ANY `usize` offset (including
//!   `usize::MAX`) and are `Some` iff `off + width <= buf.len()`.
//! - P3 all-or-nothing writes: a refused write leaves every buffer
//!   byte untouched; a landed write changes exactly `off..off+width`.
//! - P4 oracle parity: optimized reads agree with the naive byte-loop
//!   oracle, including the `None` bounds behavior, byte for byte.
#![allow(dead_code)]

use crate::oracle::{naive_read_u16, naive_read_u32};
use crate::{
    read_i64, read_u16, read_u32, read_u64, write_i64, write_u16, write_u32, write_u64,
    Endianness,
};

/// Symbolic byte order (`Endianness` carries no `Arbitrary` impl, so
/// the harness selects it with one symbolic bit).
fn any_order() -> Endianness {
    if kani::any::<bool>() {
        Endianness::Big
    } else {
        Endianness::Little
    }
}

/// P1: every width round-trips exactly at a symbolic in-bounds offset
/// in a symbolic byte order — encode-then-decode is lossless.
#[kani::proof]
fn write_then_read_roundtrips_exactly() {
    let mut buf = [0u8; 16];
    let e = any_order();

    let off16: usize = kani::any();
    kani::assume(off16 <= 14);
    let v16: u16 = kani::any();
    assert_eq!(write_u16(&mut buf, off16, v16, e), Some(()));
    assert_eq!(read_u16(&buf, off16, e), Some(v16));

    let off32: usize = kani::any();
    kani::assume(off32 <= 12);
    let v32: u32 = kani::any();
    assert_eq!(write_u32(&mut buf, off32, v32, e), Some(()));
    assert_eq!(read_u32(&buf, off32, e), Some(v32));

    let off64: usize = kani::any();
    kani::assume(off64 <= 8);
    let v64: u64 = kani::any();
    assert_eq!(write_u64(&mut buf, off64, v64, e), Some(()));
    assert_eq!(read_u64(&buf, off64, e), Some(v64));

    let vi64: i64 = kani::any();
    assert_eq!(write_i64(&mut buf, off64, vi64, e), Some(()));
    assert_eq!(read_i64(&buf, off64, e), Some(vi64));
}

/// P2: totality over the FULL `usize` offset domain — no panic
/// (including at `usize::MAX`, where `off + width` overflows), and the
/// result is `Some` iff `off + width <= buf.len()`.
#[kani::proof]
fn reads_are_none_past_bounds_and_never_panic() {
    let buf = [7u8; 8];
    let off: usize = kani::any();
    let e = any_order();
    // widths 2, 4, 8 against an 8-byte buffer
    assert_eq!(read_u16(&buf, off, e).is_some(), off <= 6);
    assert_eq!(read_u32(&buf, off, e).is_some(), off <= 4);
    assert_eq!(read_i64(&buf, off, e).is_some(), off == 0);
}

/// P3: writes are all-or-nothing — a refused write leaves every byte
/// untouched; a landed write changes exactly `off..off+4` (SPEC.md:
/// in-bounds writes are total, refused writes do not tear).
#[kani::proof]
fn refused_writes_leave_the_buffer_untouched() {
    let mut buf = [0xAAu8; 6];
    let off: usize = kani::any();
    let v: u32 = kani::any();
    let e = any_order();
    let wrote = write_u32(&mut buf, off, v, e);
    if wrote.is_none() {
        assert!(buf.iter().all(|&b| b == 0xAA), "no partial write");
    } else {
        // landed: round-trips at (off, e)
        assert_eq!(read_u32(&buf, off, e), Some(v));
        // and ONLY the four bytes at off..off+4 changed
        for i in 0..6usize {
            if i < off || i >= off + 4 {
                assert_eq!(buf[i], 0xAA, "byte {i} outside the write extent moved");
            }
        }
    }
}

/// P4: optimized reads agree with the forever-oracle byte for byte —
/// same `Some`/`None` bounds behavior, same assembled value — for
/// symbolic buffers, offsets covering both in- and out-of-bounds, and
/// both byte orders.
#[kani::proof]
fn reads_agree_with_the_naive_oracle() {
    let e = any_order();

    let b: [u8; 4] = kani::any();
    let off: usize = kani::any();
    kani::assume(off <= 3); // 0..=2 in bounds, 3 out
    assert_eq!(read_u16(&b, off, e), naive_read_u16(&b, off, e));

    let b8: [u8; 8] = kani::any();
    let off8: usize = kani::any();
    kani::assume(off8 <= 7); // 0..=4 in bounds, 5..=7 out
    assert_eq!(read_u32(&b8, off8, e), naive_read_u32(&b8, off8, e));
}
