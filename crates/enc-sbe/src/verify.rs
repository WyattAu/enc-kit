//! Kani verification harnesses (A3 proof tier, model checking).
//!
//! The frame vocabulary's hostile-input posture — `Option`-returning
//! bounds, never a panic, no out-of-bounds on truncated/corrupt
//! buffers — plus wire-format round-trips and the schema field layout,
//! checked EXHAUSTIVELY over symbolic inputs. Run with `cargo kani`
//! from the crate directory; results are recorded in REQUIREMENTS.md.
//!
//! Properties:
//! - P1 wire round-trip: `SbeHeader::encode` then `decode` at the same
//!   (off, order) restores the header exactly, for symbolic fields,
//!   both byte orders (SBE `bigEndian` is a schema flag, never a
//!   crate assumption).
//! - P2 hostile-buffer totality: header/group/varData decodes never
//!   panic for ANY `usize` offset over a fully symbolic buffer, and
//!   are `Some` iff the declared extent fits; extracted payloads stay
//!   inside the buffer (no OOB escape).
//! - P3 schema layout: hand-assembling bytes at `off`, `off+2`,
//!   `off+4`, `off+6` per the frame constants decodes to those exact
//!   fields — offsets/endianness match the layout the constants
//!   describe; `body_offset` and `group_entries_offset` agree.
//! - P4 varData prefix stripping: the payload is exactly the
//!   prefix-declared byte range; truncated declarations are `None`,
//!   never a panic (both the `u8` and `uint16` prefix variants).
#![allow(dead_code)]

use crate::{
    group_entries_offset, var_data_payload, var_data_u16_payload, GroupDimensions, SbeHeader,
    GROUP_HEADER_LEN, HEADER_LEN, VARLEN_PREFIX_LEN,
};
use enc_fixed::Endianness;

/// Symbolic byte order (one symbolic bit selects it).
fn any_order() -> Endianness {
    if kani::any::<bool>() {
        Endianness::Big
    } else {
        Endianness::Little
    }
}

/// P1: symbolic header round-trips at a symbolic in-bounds offset in
/// both byte orders; encode and decode agree on when the extent fits.
#[kani::proof]
#[kani::unwind(6)]
fn header_roundtrips_in_both_byte_orders() {
    let mut buf = [0u8; 16];
    let h = SbeHeader {
        block_length: kani::any(),
        template_id: kani::any(),
        schema_id: kani::any(),
        version: kani::any(),
    };
    let e = any_order();
    let off: usize = kani::any();
    kani::assume(off <= 8);
    let wrote = h.encode(&mut buf, off, e);
    let got = SbeHeader::decode(&buf, off, e);
    assert_eq!(wrote.is_some(), got.is_some(), "same extent contract");
    assert_eq!(got, Some(h), "encode-then-decode is lossless");
    assert_eq!(SbeHeader::body_offset(off), off + HEADER_LEN);
}

/// P2: hostile-buffer posture over a FULLY symbolic 15-byte buffer
/// (one byte short of a header) and the FULL `usize` offset domain:
/// decodes never panic and are `Some` iff the declared extent fits;
/// extracted varData payloads stay inside the buffer.
#[kani::proof]
#[kani::unwind(6)]
fn hostile_buffers_decode_to_none_never_panic() {
    let buf: [u8; 15] = kani::any();
    let e = any_order();
    let off: usize = kani::any();
    // header extent is off + 8 against 15 bytes
    assert_eq!(SbeHeader::decode(&buf, off, e).is_some(), off <= 7);
    // group-dimension extent is off + 4
    assert_eq!(GroupDimensions::decode(&buf, off, e).is_some(), off <= 11);
    // varData: prefix byte must exist, and any decoded payload stays in-buffer
    if let Some(v) = var_data_payload(&buf, off) {
        assert!(v.payload.len() <= 14, "payload escapes the buffer");
    }
    if let Some(v) = var_data_u16_payload(&buf, off, e) {
        assert!(v.payload.len() <= 13, "payload escapes the buffer");
    }
}

/// Write one `u16` into the harness buffer by hand (no crate helpers,
/// so the layout check is independent of the crate's own writers).
fn put_u16(buf: &mut [u8], at: usize, v: u16, e: Endianness) {
    let bytes = match e {
        Endianness::Little => v.to_le_bytes(),
        Endianness::Big => v.to_be_bytes(),
    };
    buf[at] = bytes[0];
    buf[at + 1] = bytes[1];
}

/// P3: the frame layout the constants describe — header fields at
/// `off`, `off+2`, `off+4`, `off+6`; the dimension block directly
/// after; a varData field after that. Hand-assembly (no crate write
/// helpers) decodes to the exact planted fields.
#[kani::proof]
#[kani::unwind(6)]
fn field_offsets_match_the_frame_layout() {
    let mut buf = [0u8; 20];
    let (bl, tid, sid, ver): (u16, u16, u16, u16) =
        (kani::any(), kani::any(), kani::any(), kani::any());
    let e = any_order();
    let off: usize = kani::any();
    kani::assume(off <= 4); // header + dims + varData(prefix + payload ≤ 3) fits 20 bytes

    put_u16(&mut buf, off, bl, e);
    put_u16(&mut buf, off + 2, tid, e);
    put_u16(&mut buf, off + 4, sid, e);
    put_u16(&mut buf, off + 6, ver, e);
    let h = SbeHeader::decode(&buf, off, e).expect("hand-assembled header fits");
    assert_eq!(
        (h.block_length, h.template_id, h.schema_id, h.version),
        (bl, tid, sid, ver),
        "fields decode from exactly the planted offsets"
    );

    let dims = GroupDimensions {
        block_length: kani::any(),
        num_in_group: kani::any(),
    };
    let d = off + HEADER_LEN;
    put_u16(&mut buf, d, dims.block_length, e);
    put_u16(&mut buf, d + 2, dims.num_in_group, e);
    assert_eq!(group_entries_offset(d), Some(d + GROUP_HEADER_LEN));
    assert_eq!(GroupDimensions::decode(&buf, d, e), Some(dims));

    let payload: u8 = kani::any();
    kani::assume(payload <= 3); // fits: d + 4 + 1 + 3 <= 7 + 4 + 1 + 3 = 15 < 20
    buf[d + GROUP_HEADER_LEN] = payload;
    for i in 0..usize::from(payload) {
        buf[d + GROUP_HEADER_LEN + 1 + i] = 0xC7;
    }
    let v = var_data_payload(&buf, d + GROUP_HEADER_LEN).expect("planted varData fits");
    assert_eq!(v.payload.len(), usize::from(payload));
    // concrete loop bound: payload ≤ 3
    for i in 0..3usize {
        if i < usize::from(payload) {
            assert_eq!(buf[d + GROUP_HEADER_LEN + 1 + i], 0xC7);
        }
    }
}

/// P4: varData strips the prefix exactly — the payload is precisely
/// the declared byte range; a prefix promising more than the buffer
/// holds is `None`, never a panic. Both prefix widths.
#[kani::proof]
#[kani::unwind(16)]
fn var_data_strips_the_prefix_exactly() {
    let buf: [u8; 12] = kani::any();

    let off: usize = kani::any();
    kani::assume(off <= 11); // the one-byte prefix itself must exist
    let len = usize::from(buf[off]);
    match var_data_payload(&buf, off) {
        Some(v) => {
            assert_eq!(v.payload.len(), len, "u8 prefix is exact");
            // concrete loop bound (buffer is 12 bytes); Some ⇒ off+1+len ≤ 12
            for i in 0..12usize {
                if i < len {
                    assert_eq!(
                        v.payload[i],
                        buf[off + VARLEN_PREFIX_LEN + i],
                        "payload byte {i}"
                    );
                }
            }
        }
        None => assert!(
            off + VARLEN_PREFIX_LEN + len > buf.len(),
            "refusal means declared payload exceeds the buffer"
        ),
    }

    let off16: usize = kani::any();
    kani::assume(off16 <= 9); // the two-byte prefix must exist
    let e = any_order();
    let raw = u16::from(buf[off16]) | (u16::from(buf[off16 + 1]) << 8);
    let len16 = usize::from(match e {
        Endianness::Little => raw,
        Endianness::Big => raw.swap_bytes(),
    });
    match var_data_u16_payload(&buf, off16, e) {
        Some(v) => {
            assert_eq!(v.payload.len(), len16, "u16 prefix is exact");
            // concrete loop bound; Some ⇒ off16+2+len16 ≤ 12
            for i in 0..12usize {
                if i < len16 {
                    assert_eq!(v.payload[i], buf[off16 + 2 + i], "payload byte {i}");
                }
            }
        }
        None => assert!(
            off16 + 2 + len16 > buf.len(),
            "refusal means declared payload exceeds the buffer"
        ),
    }
}
