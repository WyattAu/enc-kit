//! The FIX SBE frame vocabulary, built on the checked primitive layer.
//!
//! The estate's SBE wire base (ADR-0024): both prior implementations
//! (wire-kit's `sbe`, omni-sbe's ladder) speak this format, so the estate
//! standardizes on the industry format instead of a third in-house one.
//! This crate owns the shared vocabulary: the 8-byte message header,
//! repeating-group dimension blocks, and variable-length data fields.
//! Typed message accessors stay in the domain crates; this layer is the
//! frame, not the messages.
//!
//! Every decode takes the frame's byte order explicitly (SBE schemas
//! declare `bigEndian="true"` or not; the crate never assumes). Bounds
//! behavior is the [`enc_fixed`] hostile-buffer posture: out-of-bounds
//! access is `Option`, never a panic. `no_std`, zero allocation.
//!
//! Hot path contract: no panics, no allocation, no syscalls, `no_std`.

#![no_std]

use enc_fixed::{read_u16, Endianness};

#[cfg(kani)]
mod verify;

/// The message header is always 8 bytes: `blockLength`, `templateId`,
/// `schemaId`, `version`, each `u16`.
pub const HEADER_LEN: usize = 8;
/// A repeating-group dimension block: `blockLength` + `numInGroup`.
pub const GROUP_HEADER_LEN: usize = 4;
/// A variable-length data field carries a one-byte length prefix.
pub const VARLEN_PREFIX_LEN: usize = 1;

/// The 8-byte SBE message header, decoded field by field.
///
/// Hostile-buffer posture: field accessors return `None` past the
/// header's extent rather than panicking. Construct via
/// [`SbeHeader::decode`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SbeHeader {
    /// Bytes in the root block (after the header itself).
    pub block_length: u16,
    /// Which message template this frame carries.
    pub template_id: u16,
    /// Which schema the producer compiled against.
    pub schema_id: u16,
    /// The schema version this frame was written with.
    pub version: u16,
}

impl SbeHeader {
    /// Decode the header at `off` (usually `0`) in the given byte order.
    /// `None` when the buffer does not hold [`HEADER_LEN`] bytes there.
    #[must_use]
    pub fn decode(buf: &[u8], off: usize, e: Endianness) -> Option<Self> {
        let end = off.checked_add(HEADER_LEN)?;
        if buf.len() < end {
            return None;
        }
        Some(Self {
            block_length: read_u16(buf, off, e)?,
            template_id: read_u16(buf, off + 2, e)?,
            schema_id: read_u16(buf, off + 4, e)?,
            version: read_u16(buf, off + 6, e)?,
        })
    }

    /// Encode the header at `off` in the given byte order. `None` (with
    /// the buffer untouched) when the buffer is too short.
    #[must_use = "an ignored failed write silently truncates the frame"]
    pub fn encode(&self, buf: &mut [u8], off: usize, e: Endianness) -> Option<()> {
        let end = off.checked_add(HEADER_LEN)?;
        if buf.len() < end {
            return None;
        }
        enc_fixed::write_u16(buf, off, self.block_length, e)?;
        enc_fixed::write_u16(buf, off + 2, self.template_id, e)?;
        enc_fixed::write_u16(buf, off + 4, self.schema_id, e)?;
        enc_fixed::write_u16(buf, off + 6, self.version, e)
    }

    /// Byte offset of the root block's first byte (right after the
    /// header). Total: `off + HEADER_LEN` cannot overflow `usize` here
    /// because decode/encode already proved `off + HEADER_LEN` is in
    /// bounds.
    #[must_use]
    pub fn body_offset(off: usize) -> usize {
        off + HEADER_LEN
    }
}

/// The dimension block that opens every repeating group:
/// `blockLength` + `numInGroup`, each `u16`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GroupDimensions {
    /// Bytes per group entry.
    pub block_length: u16,
    /// How many entries follow the dimension block.
    pub num_in_group: u16,
}

impl GroupDimensions {
    /// Decode a group dimension block at `off` in the given byte order.
    /// `None` past the buffer's end.
    #[must_use]
    pub fn decode(buf: &[u8], off: usize, e: Endianness) -> Option<Self> {
        let end = off.checked_add(GROUP_HEADER_LEN)?;
        if buf.len() < end {
            return None;
        }
        Some(Self {
            block_length: read_u16(buf, off, e)?,
            num_in_group: read_u16(buf, off + 2, e)?,
        })
    }

    /// Encode a group dimension block at `off`. `None` (buffer untouched)
    /// when the buffer is too short.
    #[must_use = "an ignored failed write silently truncates the frame"]
    pub fn encode(&self, buf: &mut [u8], off: usize, e: Endianness) -> Option<()> {
        let end = off.checked_add(GROUP_HEADER_LEN)?;
        if buf.len() < end {
            return None;
        }
        enc_fixed::write_u16(buf, off, self.block_length, e)?;
        enc_fixed::write_u16(buf, off + 2, self.num_in_group, e)
    }
}

/// Byte offset of the first group entry, given the dimension block's own
/// offset. `None` on overflow of the arithmetic itself (never on buffer
/// length: entry data may legitimately extend to the buffer's end).
#[must_use]
pub fn group_entries_offset(dims_off: usize) -> Option<usize> {
    dims_off.checked_add(GROUP_HEADER_LEN)
}

/// A variable-length data field: one `u8` length prefix, then that many
/// payload bytes.
///
/// The SBE v1.0 varData prefix is one byte (payloads up to 255 bytes);
/// schemas declare larger prefixes as `length` types of `uint16`, which
/// this crate models as a plain two-byte prefix via
/// [`var_data_u16_payload`]. The variant is chosen by the schema, not
/// inferred.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VarData<'a> {
    /// The payload bytes (the length prefix is stripped).
    pub payload: &'a [u8],
}

/// Decode a one-byte-prefixed varData field at `off`. `None` when the
/// prefix or the declared payload exceeds the buffer.
#[must_use]
pub fn var_data_payload(buf: &[u8], off: usize) -> Option<VarData<'_>> {
    let len = *buf.get(off)?;
    let start = off.checked_add(VARLEN_PREFIX_LEN)?;
    let end = start.checked_add(usize::from(len))?;
    Some(VarData {
        payload: buf.get(start..end)?,
    })
}

/// Decode a `uint16`-prefixed varData field at `off` in the given byte
/// order (SBE schemas that declare `length` as `uint16`).
#[must_use]
pub fn var_data_u16_payload(buf: &[u8], off: usize, e: Endianness) -> Option<VarData<'_>> {
    let len = read_u16(buf, off, e)?;
    let start = off.checked_add(2)?;
    let end = start.checked_add(usize::from(len))?;
    Some(VarData {
        payload: buf.get(start..end)?,
    })
}

#[cfg(test)]
// Test code: panics are the failure signal.
#[allow(clippy::panic, clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::{
        group_entries_offset, var_data_payload, var_data_u16_payload, GroupDimensions, SbeHeader,
        GROUP_HEADER_LEN, HEADER_LEN,
    };
    use crate::Endianness;

    fn header_bytes(e: Endianness) -> [u8; HEADER_LEN] {
        let mut buf = [0u8; HEADER_LEN];
        let h = SbeHeader {
            block_length: 60,
            template_id: 7,
            schema_id: 0x574B,
            version: 1,
        };
        h.encode(&mut buf, 0, e).expect("header fits");
        buf
    }

    #[test]
    fn header_roundtrips_both_orders() {
        for e in [Endianness::Little, Endianness::Big] {
            let buf = header_bytes(e);
            let got = SbeHeader::decode(&buf, 0, e).expect("decodes");
            assert_eq!(got.block_length, 60);
            assert_eq!(got.template_id, 7);
            assert_eq!(got.schema_id, 0x574B);
            assert_eq!(got.version, 1);
            assert_eq!(SbeHeader::body_offset(0), HEADER_LEN);
        }
    }

    #[test]
    fn short_buffers_are_none_not_panics() {
        let buf = header_bytes(Endianness::Little);
        assert_eq!(SbeHeader::decode(&buf[..7], 0, Endianness::Little), None);
        assert_eq!(SbeHeader::decode(&buf, 1, Endianness::Little), None);
        let mut short = [0u8; 7];
        assert_eq!(
            SbeHeader {
                block_length: 1,
                template_id: 1,
                schema_id: 1,
                version: 1
            }
            .encode(&mut short, 0, Endianness::Little),
            None,
            "encode refuses a short buffer"
        );
        // and leaves it untouched
        assert!(short.iter().all(|&b| b == 0));
    }

    #[test]
    fn group_dimensions_roundtrip() {
        for e in [Endianness::Little, Endianness::Big] {
            let mut buf = [0u8; GROUP_HEADER_LEN];
            let dims = GroupDimensions {
                block_length: 12,
                num_in_group: 3,
            };
            dims.encode(&mut buf, 0, e).expect("fits");
            let got = GroupDimensions::decode(&buf, 0, e).expect("decodes");
            assert_eq!(got, dims);
            assert_eq!(group_entries_offset(0), Some(GROUP_HEADER_LEN));
        }
    }

    #[test]
    fn var_data_strips_the_prefix() {
        let buf = [3, 0xAA, 0xBB, 0xCC, 0xFF];
        let got = var_data_payload(&buf, 0).expect("decodes");
        assert_eq!(got.payload, &[0xAA, 0xBB, 0xCC]);
        // Truncated payload: the prefix promises more than the buffer has.
        assert_eq!(var_data_payload(&buf[..3], 0), None);
        assert_eq!(var_data_payload(&[], 0), None);
    }

    #[test]
    fn u16_prefixed_var_data_both_orders() {
        for e in [Endianness::Little, Endianness::Big] {
            let mut buf = [0u8; 6];
            assert_eq!(enc_fixed::write_u16(&mut buf, 0, 4, e), Some(()));
            buf[2..6].copy_from_slice(&[1, 2, 3, 4]);
            let got = var_data_u16_payload(&buf, 0, e).expect("decodes");
            assert_eq!(got.payload, &[1, 2, 3, 4]);
        }
        let mut buf = [0u8; 3];
        assert_eq!(
            enc_fixed::write_u16(&mut buf, 0, 9, Endianness::Little),
            Some(())
        );
        assert_eq!(var_data_u16_payload(&buf, 0, Endianness::Little), None);
    }
}
