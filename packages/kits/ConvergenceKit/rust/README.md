# convergence-kit (Rust)

Rust port of the Swift `ConvergenceKit` package. Sync abstraction layer over PersistenceKit with two backends: None (passthrough) and Federation (Ed25519 peer-to-peer).

CloudKit is Apple-only and omitted from the Rust port; the Swift side handles iCloud transport.

## What ships

- Core types: `SyncDirection`, `ConflictPolicy`, `SyncedTable`, `SyncManifest`, `SyncReceipt`, `SyncEventKind`, `SyncEvent`, `SyncState`, `SyncError`
- Wire format (serde-derived): `SyncRecord`, `SyncValueBox` (discriminated union over all 13 `TypedValue` variants), `SyncValueMap`, `PackedHLC`, `FingerprintWire`
- `SyncEngine` trait (synchronous, as PersistenceKit's Rust trait is)
- `NoSyncEngine`: passthrough backend; enable/disable succeed trivially, push/pull return empty receipts, subscribe returns an immediately-disconnected receiver
- `FederationSyncEngine`: Ed25519-authenticated peer-to-peer backend. Transport is pluggable behind the `Relay` trait; the in-process `FederationRelay` serves local peering and tests.
- Observer-driven outbox: `enable` subscribes to the storage observer (`observe(table, [Insert, Update, Delete])`) for every table whose direction is not `PullOnly` and auto-populates the outbox: each observed `TableChange` is mapped to a `SyncRecord` (minting an HLC through the engine's `HLCGenerator`) on a per-table worker thread. Outbox entries are stored durably in the `_fed_outbox` side table. The explicit `enqueue(record)` entry point remains available for callers that mint records directly. Observer workers are stopped and joined on `disable`.
- `LocalIdentity`, `PeerIdentity`, `verify_signature` (Ed25519 via `ed25519-dalek` v2)
- Pairing types: `HyperplaneFamilySpec`, `PairingProposal`, `PairingAcceptance`, `proposal_signing_bytes` for canonical byte encoding
- Conflict enforcement at the receive boundary: all five `ConflictPolicy` arms (`LastWriterWinsByHLC`, `RemoteWins`, `LocalWins`, `AppendOnly`, `FieldLevelLWW`) are applied in `apply_record` on every inbound pull. `LastWriterWinsByHLC` compares the incoming HLC against the stored HLC and drops stale writes, and deletes older than a live stored HLC (a delete below a local tombstone stamp applies and keeps the larger tombstone HLC); `RemoteWins` overwrites unconditionally; `LocalWins` inserts only when the row is absent; `AppendOnly` rejects remote deletes (unless the table allows tombstones, when deletes follow `LastWriterWinsByHLC`); `FieldLevelLWW` merges column by column on per-column HLCs. The contract for each is in `docs/reference/CONVERGENCEKIT_SPEC.md`.

## What does NOT ship

- CloudKit backend (Apple-only; the Swift side handles iCloud)
- A network transport for Federation: only the in-process `FederationRelay` is provided. A remote transport is another `Relay` implementation and needs no engine change; see `docs/reference/CONVERGENCEKIT_SPEC.md`. Push is triggered by the host.
- Peer revocation and key rotation: there is no `revoke()` or key-rotation path (see `docs/reference/CONVERGENCEKIT_SPEC.md`).

The sync contract these backends serve, including the operational-store extensions, is in `docs/engineering/SYSTEM_ENGINEERING_REFERENCE.md#43-convergencekit-contract`.

## Tests

Two test programs; `autotests` is off in `Cargo.toml`, so no test file is its own program:
- `tests/main.rs`: the unit program; it includes the per-area test files under `tests/`.
- `tests/integration/main.rs`: the integration program, built only when selected with `GROUP=integration`.

## Building

```
make build-one DIR=packages/kits/ConvergenceKit/rust
make test-one DIR=packages/kits/ConvergenceKit/rust
make test-one DIR=packages/kits/ConvergenceKit/rust GROUP=integration
```

The second line runs the unit group; the third runs the integration group.

Requires Rust 1.75+ (`rust-version` in `Cargo.toml`) and the sibling crates `substrate-types` (`libs/SubstrateTypes/rust`) and `persistence-kit` (`packages/kits/PersistenceKit/rust`).

## See also

- Swift counterpart: `packages/kits/ConvergenceKit/Sources/`
- Specification: `docs/reference/CONVERGENCEKIT_SPEC.md`
- Design record: `docs/engineering/SYSTEM_ENGINEERING_REFERENCE.md#43-convergencekit-contract`
- Kit graph rule: `docs/engineering/SYSTEM_ENGINEERING_REFERENCE.md#21-dependency-direction-and-kit-ownership`
