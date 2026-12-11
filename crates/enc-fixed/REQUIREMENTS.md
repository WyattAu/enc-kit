# REQUIREMENTS.md — enc-fixed

Proof tiers for the checked primitive byte layer (ADR-0024). The
crate's hostile-buffer contract — `Option`/`Result` bounds, never a
panic; exact byte-order round-trips; all-or-nothing writes; oracle
parity — is claimed at three tiers; this file lists the evidence per
tier (A3 acceptance).

## Property tier (property tests, `tests/`)

Sampled over random inputs in CI (`rust-kit` quality job): differential
tests against the forever-oracle (`src/oracle.rs`) — bounds `None`
cases bit-for-bit, all-or-nothing write behavior, both byte orders.

## Model-checking tier (kani, `src/verify.rs`)

Exhaustive over symbolic inputs — the properties property tests can
only sample. Verified with cargo-kani 0.67.0 on 2026-12-03; rerun via
`cargo kani` from the crate directory.

| ID | Property | Harness | Result |
|---|---|---|---|
| P1 | Round-trip: `write_*` then `read_*` at the same (off, order) returns the value exactly — lossless for every representable value, both endiannesses | `write_then_read_roundtrips_exactly` | VERIFIED (u16/u32/u64/i64, ‖off‖ bounded to the 16-byte buffer, full value domains) |
| P2 | Totality: reads never panic for ANY `usize` offset (incl. `usize::MAX` overflow) and are `Some` iff `off + width ≤ buf.len()` | `reads_are_none_past_bounds_and_never_panic` | VERIFIED (full `usize` offset domain, 8-byte buffer) |
| P3 | All-or-nothing writes: a refused write leaves every byte untouched; a landed write changes exactly `off..off+width` (SPEC.md normative rule) | `refused_writes_leave_the_buffer_untouched` | VERIFIED (full `usize` offset domain, symbolic `u32` value) |
| P4 | Oracle parity: optimized reads agree byte-for-byte with the naive oracle — same `Some`/`None` bounds behavior, same value | `reads_agree_with_the_naive_oracle` | VERIFIED (symbolic 4- and 8-byte buffers, both orders; u16/u32) |

## Lean tier

Not claimed. The bounds checks are linear `usize` reasoning the
`checked_add` + `get` forms make trivially sound at the Rust level; a
Lean statement would restate slice-bounds semantics. Claim it only if
a cross-crate wire-format theorem (e.g. SBE frame-length algebra)
needs it.

## Measurement tier

| Crate | Tier | Why | MS items N/A |
|---|---|---|---|
| enc-fixed | T2 | Byte-layer codec; hostile-input bounds risk | MS-6 (no service or deployment to attach percentile budgets to), MS-7 (not distributed as a binary), MS-12 (no telemetry or sampling estimators) |

All items not listed N/A apply at the T2 column of the measurement
standard (MS-1 is this declaration; gating where the column marks G,
advisory where it marks A).
