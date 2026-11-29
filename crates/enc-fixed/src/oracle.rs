//! Naive byte-loop reference forms: the forever-oracle.
//!
//! Assemble values one byte at a time, the way a spec reader would.
//! Differential tests (tests/props.rs) prove the optimized forms agree
//! index-for-index (including `None` bounds behavior). Do not optimize
//! this module; do not delete it.

use crate::Endianness;

/// Byte-by-byte `u16` read with the same bounds behavior as the crate's
/// `read_u16` (`None` when `off + 2 > buf.len()`).
#[must_use]
pub fn naive_read_u16(buf: &[u8], off: usize, e: Endianness) -> Option<u16> {
    let b0 = *buf.get(off)?;
    let b1 = *buf.get(off.checked_add(1)?)?;
    Some(match e {
        Endianness::Little => u16::from(b0) | (u16::from(b1) << 8),
        Endianness::Big => (u16::from(b0) << 8) | u16::from(b1),
    })
}

/// Byte-by-byte `u32` read (`None` when `off + 4 > buf.len()`).
#[must_use]
pub fn naive_read_u32(buf: &[u8], off: usize, e: Endianness) -> Option<u32> {
    let mut acc = 0u32;
    for i in 0..4usize {
        let b = u32::from(*buf.get(off.checked_add(i)?)?);
        acc = match e {
            Endianness::Little => acc | (b << (8 * i)),
            Endianness::Big => (acc << 8) | b,
        };
    }
    Some(acc)
}

/// Byte-by-byte `u64` read (`None` when `off + 8 > buf.len()`).
#[must_use]
pub fn naive_read_u64(buf: &[u8], off: usize, e: Endianness) -> Option<u64> {
    let mut acc = 0u64;
    for i in 0..8usize {
        let b = u64::from(*buf.get(off.checked_add(i)?)?);
        acc = match e {
            Endianness::Little => acc | (b << (8 * i)),
            Endianness::Big => (acc << 8) | b,
        };
    }
    Some(acc)
}

/// Byte-by-byte `i64` read (`None` when `off + 8 > buf.len()`), with the
/// two's-complement assembly the spec mandates.
#[must_use]
pub fn naive_read_i64(buf: &[u8], off: usize, e: Endianness) -> Option<i64> {
    let mut acc: i64 = 0;
    match e {
        Endianness::Little => {
            for i in (0..8usize).rev() {
                let b = i64::from(*buf.get(off.checked_add(i)?)?);
                acc = (acc << 8) | b;
            }
        }
        Endianness::Big => {
            for i in 0..8usize {
                let b = i64::from(*buf.get(off.checked_add(i)?)?);
                acc = (acc << 8) | b;
            }
        }
    }
    Some(acc)
}

/// Byte-by-byte `u16` write (`None` when `off + 2 > buf.len()`, buffer
/// untouched: the bounds check runs over all positions before any byte
/// lands, mirroring the optimized form's all-or-nothing contract).
pub fn naive_write_u16(buf: &mut [u8], off: usize, v: u16, e: Endianness) -> Option<()> {
    // Dry bounds pass first: a partial write on refusal would diverge
    // from the optimized all-or-nothing behavior (caught by differential
    // testing 2026-11-29).
    for i in 0..2usize {
        buf.get(off.checked_add(i)?)?;
    }
    // deliberate truncating casts: the low/high bytes ARE the wanted values
    let [b0, b1] = v.to_be_bytes();
    let [lo, hi] = v.to_le_bytes();
    let bytes = match e {
        Endianness::Little => [lo, hi],
        Endianness::Big => [b0, b1],
    };
    for (i, b) in bytes.iter().enumerate() {
        *buf.get_mut(off + i)? = *b;
    }
    Some(())
}
