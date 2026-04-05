# Alphpoker Chain Audit Skeleton

This repository is a chain-first extraction intended for Alephium review.

It carries only three bounded surfaces:

- Ralph contract sources for custody, settlement release, and player withdrawal.
- A Rust-native contract intent and execution boundary.
- An explicit halt-first recovery policy for ambiguous chain interaction.

It intentionally does not carry the larger game runtime, UI, websocket transport, or a TypeScript Alephium SDK layer.

## Scope

In scope:

- `contracts/alephium/*.ral`
- `crates/poker-chain/src/intents.rs`
- `crates/poker-chain/src/executor.rs`
- `crates/poker-chain/src/manifest.rs`
- `AUDIT_SCOPE.md`

Out of scope:

- browser client or frontend review
- multiplayer table orchestration
- reconnect transport behavior
- persistence, event journal, and replay store
- optimization or product-level end-to-end deployment work

## Run

```powershell
cargo test
cargo run -p poker-chain --example audit_manifest
```

## Review Order

1. `AUDIT_SCOPE.md`
2. `contracts/alephium/TableEscrow.ral`
3. `contracts/alephium/SettlementRelease.ral`
4. `contracts/alephium/PlayerDeposit.ral`
5. `crates/poker-chain/src/intents.rs`
6. `crates/poker-chain/src/executor.rs`

## Current Non-Claims

- No live Rust RPC executor is implemented here.
- No wallet UX exists here.
- No full poker engine or turn system exists here.
- No claim is made that this repo is a production deployment bundle.

The point of this extraction is narrower: give the Alephium team one small package to audit around on-chain roles, authorization, replay resistance, and failure handling.