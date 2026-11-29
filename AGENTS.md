# AGENTS.md

The estate's canonical encoding kit (ADR-0024): checked fixed-width
primitives (`enc-fixed`) and the FIX SBE frame vocabulary (`enc-sbe`).
SPEC.md in the repo root is the normative standard; changes to the
standard amend SPEC.md under ADR, never implementations in place.

## The contract
- Estate roadmap Part 4 (engineering-standards/docs/ROADMAP.md) governs
  this repo: L0 leaf, tier-A lints, hostile-buffer posture, no_std.
- Every crate ships src/oracle.rs (naive reference, never deleted),
  proptest differential tests (bounds None cases bit-for-bit), and an
  iai bench (ADR-0022).
- All-or-nothing writes: a refused write leaves the buffer unchanged
  (differential-tested).
- Do not weaken inherited lints; #[allow] needs a one-line justification.
- No unsafe anywhere in this kit.
