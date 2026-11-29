# enc-kit SPEC — the estate data-encoding standard

Status: draft-for-adoption 2026-11-29 · Governed by ADR-0024 · The
normative sections below define byte-order, bounds, and extension rules
for every estate crate that touches wire bytes. Changes amend this
document under ADR, never by editing implementations in place.

## 1. Layer position

1.1. enc-kit crates are L0 leaves: zero runtime estate dependencies.
1.2. Any estate crate may depend on enc-kit; no enc-kit crate may depend
     on any other estate crate.
1.3. Hand-rolling `read_*_at`/`write_*_bytes`-style byte-slice
     primitives in estate crates is prohibited. Format-parity forks of
     external standards (MP4, ID3, SQLite btree) are exempt: they
     implement third-party formats byte-for-byte.

## 2. Byte order

2.1. Byte order is an explicit per-call argument (`Endianness`), never
     a crate-global or type-global default.
2.2. Little-endian and big-endian must both be supported at every
     primitive layer; a layer may not quietly assume one order.
2.3. Multi-byte values assemble from bytes `off..off + width` in
     address order per the selected byte order (LE: least significant
     byte first; BE: most significant first).

## 3. Bounds behavior (hostile-buffer posture)

3.1. Every read of `n` bytes at `off` requires `off + n <= buf.len()`;
     the access is `Option`/`Result`, never a panic, never a slice-index.
3.2. Offset arithmetic that could overflow (`off + n`) is checked
     arithmetic; overflow yields the same `None`/error as an
     out-of-bounds access.
3.3. Every write is all-or-nothing: a refused write leaves the buffer
     byte-for-byte unchanged (differential-tested).
3.4. Decode paths treat every length and offset as hostile: declared
     lengths larger than the remaining buffer are rejections, not
     truncations.

## 4. Frame vocabulary (SBE)

4.1. The message header is 8 bytes: `blockLength`, `templateId`,
     `schemaId`, `version`, each `u16` in the frame's byte order.
4.2. A repeating group opens with a 4-byte dimension block:
     `blockLength`, `numInGroup`, each `u16`.
4.3. A variable-length data field carries a length prefix (one `u8` in
     SBE v1.0; `u16` where the schema declares it), followed by exactly
     that many payload bytes.
4.4. Typed message accessors live in domain crates. enc-kit owns the
     frame, not the messages.

## 5. Proof contract (per kit AGENTS.md)

5.1. Every crate ships `src/oracle.rs` (naive reference, never deleted,
     never optimized) and proptest differential tests that cover `None`
     bounds cases bit-for-bit.
5.2. Every crate ships an iai bench; counter regressions gate (ADR-0022).
5.3. No `unsafe` anywhere in enc-kit; the kit's lints deny the panic
     family and `indexing_slicing`.

## 6. Extension rules

6.1. New primitive widths (e.g. `u128`, `f64`) extend `enc-fixed` under
     this spec's ADR requirement, with oracle + differential tests in
     the same commit.
6.2. New frame vocabularies (a different wire standard) join enc-kit as
     a new sibling crate; they may not alter `enc-fixed` semantics.
6.3. Removing or re-purposing any public API here is a breaking change:
     major version bump, ADR, and a consumer-migration note in
     estate-integration.
