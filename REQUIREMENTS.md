# Requirements: enc-kit

## IO lane

Declared per the io-lanes contract (2026-12-13). Lanes: `native-only`,
`io_uring`, `both` (IO behind a trait), `wasm` (pure logic, stdio, clock, fs).

| Crate | Lane | Reason |
|-------|------|--------|
| enc-fixed | wasm | Pure fixed-width encoding; no IO. |
| enc-sbe | wasm | Pure SBE codec; no IO. |
