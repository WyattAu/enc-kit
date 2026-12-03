//! Checked fixed-width primitive reads and writes over raw byte buffers.
//!
//! The estate's canonical byte layer (ADR-0024): every crate that touches
//! wire bytes starts here instead of hand-rolling `*_at`/`*_bytes`
//! helpers. Bounds are checked on every access (hostile-buffer posture:
//! the caller gets `Option`/`Result`, never a panic), endianness is
//! explicit per call, and the whole crate is `no_std` with zero
//! allocation on any path.
//!
//! Hot path contract: no panics, no allocation, no syscalls, `no_std`.
//! The naive reference lives in [`oracle`] and is kept forever for
//! differential testing (enc-kit AGENTS.md).
//!
//! Normative rules (SPEC.md in the repo root): byte order is a per-call
//! argument (never crate-global); every read of `n` bytes at `off`
//! requires `off + n <= buf.len()` and reads bytes `off..off + n` in
//! address order; every write is total (in-bounds writes cannot fail);
//! extends require an ADR.

#![no_std]

/// The forever-oracle for differential testing: naive byte-loop reference
/// forms, never optimized. Do not optimize this module; do not delete it.
pub mod oracle;

#[cfg(kani)]
mod verify;

/// Byte order of a primitive access, explicit per call, never
/// crate-global. Matches the SBE `bigEndian` schema flag and the two
/// corpus conventions the estate actually meets (market-data LE, network
/// BE).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Endianness {
    /// Little-endian fields (the market-data corpus's declared order).
    #[default]
    Little,
    /// Big-endian fields (SBE `bigEndian="true"` schemas, network order).
    Big,
}

macro_rules! read_at {
    ($name:ident, $ty:ty, $width:expr, $from_le:path, $from_be:path, $doc:expr) => {
        #[doc = $doc]
        ///
        /// Returns `None` when `off + width > buf.len()`. Reads exactly
        /// `width` bytes at `off..off + width`, assembled in the given
        /// byte order.
        #[must_use]
        pub fn $name(buf: &[u8], off: usize, e: Endianness) -> Option<$ty> {
            let end = off.checked_add($width)?;
            let bytes = buf.get(off..end)?;
            let mut raw = [0u8; $width];
            raw.copy_from_slice(bytes);
            Some(match e {
                Endianness::Little => $from_le(raw),
                Endianness::Big => $from_be(raw),
            })
        }
    };
}

macro_rules! write_at {
    ($name:ident, $ty:ty, $width:expr, $to_le:path, $to_be:path, $doc:expr) => {
        #[doc = $doc]
        ///
        /// Writes exactly `width` bytes at `off..off + width` in the given
        /// byte order. Returns `Some(())` on success, `None` when
        /// `off + width > buf.len()` (the buffer is left untouched).
        #[must_use = "an ignored failed write silently truncates the frame"]
        pub fn $name(buf: &mut [u8], off: usize, v: $ty, e: Endianness) -> Option<()> {
            let end = off.checked_add($width)?;
            let out = buf.get_mut(off..end)?;
            let raw = match e {
                Endianness::Little => $to_le(v),
                Endianness::Big => $to_be(v),
            };
            out.copy_from_slice(&raw);
            Some(())
        }
    };
}

read_at!(
    read_u16,
    u16,
    2,
    u16::from_le_bytes,
    u16::from_be_bytes,
    "Read a `u16` at `off` in the given byte order."
);
read_at!(
    read_u32,
    u32,
    4,
    u32::from_le_bytes,
    u32::from_be_bytes,
    "Read a `u32` at `off` in the given byte order."
);
read_at!(
    read_u64,
    u64,
    8,
    u64::from_le_bytes,
    u64::from_be_bytes,
    "Read a `u64` at `off` in the given byte order."
);
read_at!(
    read_i64,
    i64,
    8,
    i64::from_le_bytes,
    i64::from_be_bytes,
    "Read an `i64` at `off` in the given byte order."
);

write_at!(
    write_u16,
    u16,
    2,
    u16::to_le_bytes,
    u16::to_be_bytes,
    "Write a `u16` at `off` in the given byte order."
);
write_at!(
    write_u32,
    u32,
    4,
    u32::to_le_bytes,
    u32::to_be_bytes,
    "Write a `u32` at `off` in the given byte order."
);
write_at!(
    write_u64,
    u64,
    8,
    u64::to_le_bytes,
    u64::to_be_bytes,
    "Write a `u64` at `off` in the given byte order."
);
write_at!(
    write_i64,
    i64,
    8,
    i64::to_le_bytes,
    i64::to_be_bytes,
    "Write an `i64` at `off` in the given byte order."
);

#[cfg(test)]
// Test code: panics are the failure signal.
#[allow(clippy::panic, clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::{read_u16, read_u32, read_u64, write_u16, write_u32, write_u64, Endianness};

    #[test]
    fn little_and_big_disagree_on_multibyte_values() {
        let mut buf = [0u8; 8];
        assert_eq!(
            write_u64(&mut buf, 0, 0x0102_0304_0506_0708, Endianness::Little),
            Some(())
        );
        assert_eq!(buf[0], 0x08);
        assert_eq!(buf[7], 0x01);
        assert_eq!(
            read_u64(&buf, 0, Endianness::Little),
            Some(0x0102_0304_0506_0708)
        );
        assert_eq!(
            read_u64(&buf, 0, Endianness::Big),
            Some(0x0807_0605_0403_0201)
        );
    }

    #[test]
    fn out_of_bounds_reads_are_none_not_panics() {
        let buf = [1u8, 2, 3];
        assert_eq!(
            read_u16(&buf, 2, Endianness::Little),
            None,
            "needs bytes 2..4"
        );
        assert_eq!(read_u32(&buf, 0, Endianness::Big), None, "needs bytes 0..4");
        assert_eq!(
            read_u16(&buf, usize::MAX, Endianness::Little),
            None,
            "offset overflow"
        );
    }

    #[test]
    fn failed_writes_leave_the_buffer_untouched() {
        let mut buf = [9u8; 4];
        assert_eq!(write_u16(&mut buf, 3, 0xAABB, Endianness::Little), None);
        assert_eq!(buf, [9, 9, 9, 9], "no partial write");
        assert_eq!(write_u32(&mut buf, 1, 1, Endianness::Big), None);
        assert_eq!(buf, [9, 9, 9, 9]);
        // The successful write lands exactly.
        assert_eq!(write_u16(&mut buf, 2, 0x0B0C, Endianness::Little), Some(()));
        assert_eq!(buf, [9, 9, 0x0C, 0x0B]);
    }
}
