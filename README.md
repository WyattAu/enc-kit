# enc-kit

The estate's canonical encoding kit (ADR-0024): checked fixed-width
primitive access over raw buffers and the FIX SBE frame vocabulary.
`SPEC.md` is the normative standard; every estate crate that touches
wire bytes builds on this layer instead of hand-rolling byte primitives.

| Crate | Purpose |
|-------|---------|
| `enc-fixed` | checked `u16/u32/u64/i64` reads/writes, both byte orders, hostile-buffer posture, `no_std` |
| `enc-sbe` | SBE message header, repeating-group dimensions, varData fields, byte order explicit per call |

Proof contract: forever-oracle + proptest differential tests + iai-gated
benches (ADR-0022). L0 leaf: zero estate dependencies.
