# REQUIREMENTS.md — enc-sbe

Proof tiers for the FIX SBE frame vocabulary (ADR-0024). The frame
layer's hostile-input posture — `Option`-returning bounds, never a
panic, no out-of-bounds on truncated/corrupt buffers — plus
wire-format round-trips and the schema field layout are claimed at
three tiers; this file lists the evidence per tier (A3 acceptance).

## Property tier (property tests, `tests/` + `fuzz/`)

Sampled in CI (`rust-kit` quality job): header/group round-trips in
both byte orders, short-buffer refusals leaving buffers untouched,
varData prefix stripping and truncation; `cargo fuzz` `decode_frame`
target for hostile byte streams.

## Model-checking tier (kani, `src/verify.rs`)

Exhaustive over symbolic inputs — the properties property tests can
only sample. Verified with cargo-kani 0.67.0 on 2026-12-03; rerun via
`cargo kani` from the crate directory.

| ID | Property | Harness | Result |
|---|---|---|---|
| P1 | Wire round-trip: `SbeHeader::encode` then `decode` at the same (off, order) restores the header exactly, for symbolic fields in both byte orders; encode/decode agree on when the extent fits; `body_offset` = off + 8 | `header_roundtrips_in_both_byte_orders` | VERIFIED (full u16 field domains, ‖off‖ ≤ 8) |
| P2 | Hostile-buffer totality: header/group/varData decodes never panic for ANY `usize` offset over a fully symbolic buffer and are `Some` iff the declared extent fits; extracted payloads stay inside the buffer | `hostile_buffers_decode_to_none_never_panic` | VERIFIED (symbolic 15-byte buffer, full `usize` offset domain) |
| P3 | Schema layout: hand-assembled bytes (no crate writers) at off, off+2, off+4, off+6 decode to the exact planted header fields; dimension block at off+8 decodes with `group_entries_offset` agreement; planted varData payload matches its prefix | `field_offsets_match_the_frame_layout` | VERIFIED (both orders, ‖off‖ ≤ 4) |
| P4 | varData prefix stripping: payload is exactly the prefix-declared byte range, byte for byte; a prefix promising more than the buffer holds is `None`, never a panic — both `u8` and `uint16` prefix variants | `var_data_strips_the_prefix_exactly` | VERIFIED (symbolic 12-byte buffer, symbolic prefixes) |

## Lean tier

Not claimed. The layout contract is constant-offset `usize` reasoning
the checked primitive layer already bounds; a Lean statement would
restate slice-bounds semantics. Claim it only if a cross-crate
frame-length algebra theorem (e.g. total frame size from blockLength +
groups + varData) needs it.

## Measurement tier

| Crate | Tier | Why | MS items N/A |
|---|---|---|---|
| enc-sbe | T2 | Wire-format frame vocabulary; hostile-input bounds risk | MS-6 (no service or deployment to attach percentile budgets to), MS-7 (not distributed as a binary), MS-12 (no telemetry or sampling estimators) |

All items not listed N/A apply at the T2 column of the measurement
standard (MS-1 is this declaration; gating where the column marks G,
advisory where it marks A).
