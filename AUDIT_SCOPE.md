# Audit Scope

This package is prepared for Alephium review with chain logic first.

## Primary Goals

1. Validate the custody and release invariants in the Ralph contracts.
2. Validate that the Rust-side contract planning layer stays deterministic and role-aware.
3. Validate that ambiguous or non-retryable chain failure paths escalate into a recovery hold instead of continuing optimistically.

## Contract Surfaces

### TableEscrow

- player-funded deposit lock into table custody
- backend-authorized release only
- no closure while locked funds remain

### SettlementRelease

- explicit settlement pool funding
- backend-authorized payout only
- on-chain idempotency keyed by `releaseId`
- replay-safe identical release attempts

### PlayerDeposit

- player-bound deposit custody
- backend authorization required before withdrawal claim
- player-only claim path
- no closure while funds remain or authorization is still active

## Rust Surfaces

### `manifest.rs`

- explicit deployed-address inventory
- separate addresses per role instead of one overloaded placeholder

### `intents.rs`

- deterministic call planning
- stable idempotency keys
- explicit instruction ordinal for settlement fan-out
- refusal to plan cash-out against an unknown player deposit contract

### `executor.rs`

- abstract executor seam for later Rust-native RPC integration
- explicit outcome classes for submitted, confirmed, retryable failure, non-retryable failure, and ambiguous failure
- recovery escalation rules

## Questions For Alephium Review

1. Are the authority checks and signer assumptions in the Ralph contracts tight enough for the intended custody model?
2. Is the `SettlementRelease` replay behavior safe under duplicate submission and conflicting replay attempts?
3. Are there any closure, authorization, or transfer edge cases that could leak custody or allow stuck funds?
4. Does the Rust planning layer preserve the right contract role separation and idempotency boundaries?
5. Is the halt-first handling for ambiguous or non-retryable chain outcomes conservative enough?

## Explicit Non-Claims

- This package does not claim full gameplay correctness.
- This package does not claim transport or wallet-session correctness.
- This package does not include a production-ready Alephium RPC client.
- This package does not claim optimized gas strategy or final deployment automation.