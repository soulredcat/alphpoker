# Contracts

This directory contains the chain-facing contract surface only.

Included contracts:

- `alephium/TableEscrow.ral`
- `alephium/SettlementRelease.ral`
- `alephium/PlayerDeposit.ral`

The contracts are intentionally bounded around custody and payout safety. They are not packaged with a broader frontend, backend runtime, or SDK layer in this extracted audit repository.