//! Differential properties for the frame vocabulary: header and group
//! round-trips across offsets and both orders, hostile-buffer bounds.

// proptest is native-only (rusty-fork -> wait-timeout does not compile for
// wasm, io-lanes 2026-12-13); the unit tests still run under wasmtime.
#![cfg(not(target_family = "wasm"))]
#![forbid(unsafe_code)]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use enc_sbe::{GroupDimensions, SbeHeader, HEADER_LEN};
use proptest::prelude::*;

fn both() -> [enc_fixed::Endianness; 2] {
    [enc_fixed::Endianness::Little, enc_fixed::Endianness::Big]
}

/// Header encode/decode round-trips at any in-bounds offset; short
/// buffers decode `None` and refuse writes without touching bytes.
#[test]
fn header_roundtrip_at_every_offset() {
    proptest!(|(b in any::<u16>(), t in any::<u16>(), s in any::<u16>(), v in any::<u16>(), off in 0usize..16usize)| {
        let h = SbeHeader { block_length: b, template_id: t, schema_id: s, version: v };
        let mut buf = vec![0x77u8; off + HEADER_LEN];
        for e in both() {
            assert_eq!(h.encode(&mut buf, off, e), Some(()));
            assert_eq!(SbeHeader::decode(&buf, off, e), Some(h), "roundtrip at {off}");
            // the sentinel prefix survives untouched
            assert!(buf.get(..off).is_some_and(|prefix| prefix.iter().all(|&x| x == 0x77)), "encode must not write before {off}");
            // one byte short (the shifted slice loses the header's last
            // byte): decode refuses
            let shifted = buf.get(1..).unwrap_or(&[]);
            assert_eq!(SbeHeader::decode(shifted, off, e), None, "short decode refuses");
            // short encode refuses without touching the buffer
            let mut short = buf.clone();
            short.pop();
            assert_eq!(h.encode(&mut short, off, e), None, "short encode refuses");
        }
    });
}

/// Group dimensions round-trip, and entry offsets never overflow the
/// arithmetic.
#[test]
fn group_dims_roundtrip() {
    proptest!(|(bl in any::<u16>(), n in any::<u16>(), off in 0usize..16usize)| {
        let d = GroupDimensions { block_length: bl, num_in_group: n };
        let mut buf = vec![0x55u8; off + 4];
        for e in both() {
            assert_eq!(d.encode(&mut buf, off, e), Some(()));
            assert_eq!(GroupDimensions::decode(&buf, off, e), Some(d), "at {off}");
            assert!(enc_sbe::group_entries_offset(off).is_some());
        }
    });
}

/// `VarData` prefixes strip exactly: payload never includes its own length
/// byte, and declared length beyond the buffer is `None`.
#[test]
fn var_data_bounds() {
    proptest!(|(len in any::<u8>(), payload in proptest::collection::vec(any::<u8>(), 0usize..64usize))| {
        let mut buf = vec![len];
        buf.extend_from_slice(&payload);
        let got = enc_sbe::var_data_payload(&buf, 0).map(|v| v.payload.to_vec());
        let declared = usize::from(len);
        if declared <= payload.len() {
            assert_eq!(got.as_deref(), payload.get(..declared));
        } else {
            assert_eq!(got, None, "declared {len} > available {}", payload.len());
        }
    });
}
