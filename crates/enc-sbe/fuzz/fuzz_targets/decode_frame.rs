#![no_main]
//! Fuzz the hostile-input posture: random bytes through every frame
//! decoder must NEVER panic. Additionally, in-bounds header
//! encode/decode round-trips must be byte-identical (the decode
//! oracle).

use libfuzzer_sys::fuzz_target;
use std::hint::black_box;

fuzz_target!(|data: &[u8]| {
    // 1. header decode at every offset: no panic, Some implies
    //    self-consistency with encode
    for off in 0..=data.len().min(16) {
        if let Some(header) = enc_sbe::SbeHeader::decode(data, off, enc_fixed::Endianness::Little)
        {
            let mut out = vec![0u8; data.len() - off];
            if header.encode(&mut out, 0, enc_fixed::Endianness::Little).is_some() {
                let decoded = enc_sbe::SbeHeader::decode(&out, 0, enc_fixed::Endianness::Little);
                assert_eq!(decoded.as_ref(), Some(&header), "header roundtrip");
            }
        }
    }
    // 2. group dimensions + varData: no panic on hostile offsets
    if data.len() >= 4 {
        let _ = enc_sbe::GroupDimensions::decode(data, 0, enc_fixed::Endianness::Little);
        let _ = enc_sbe::var_data_payload(data, 0);
        let _ = enc_sbe::var_data_u16_payload(data, 0, enc_fixed::Endianness::Big);
    }
    black_box(data);
});
// note: `enc_fixed` is a direct dependency of this fuzz crate (the
// `Endianness` enum lives there); enc-sbe re-exports it via its own
// dependency chain, but the fuzz crate imports it explicitly.
