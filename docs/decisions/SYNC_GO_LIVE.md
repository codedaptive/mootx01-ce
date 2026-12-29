---
title: Sync go-live list
version: 0.1.17
status: active
date: 2026-11-13
description: Items the sync-compatible go-live upgrade (R-59) must clear before sync turns on; not work until sync is brought into use.
---

# Sync go-live list (R-59)

Items the sync-compatible go-live upgrade must clear before sync turns on. Not work until sync is brought into use.

- ':' wings created by older builds and synced in (F11, withdrawn R-58).
- Derived rows (kg_facts, canonical values, derivation results and parts) for erased drawers whose row was peer-deleted (security finding 1, withdrawn R-56).
- Refused content writes retried forever by the ConvergenceKit skew replays (security finding 2).

ConvergenceKit federation items (ConvergenceKit federation-defects review):
- Swift `FederationSyncEngine.pair(with:family:)` leaves a half registration when an acceptance fails after the accepter registered the proposer; Rust leaves none.
- Rust `gc_if_due` writes the GC sentinel even when the sweep failed, so a failed sweep waits 24 h. A failing-first test and fix exist in the ConvergenceKit lane, unmerged (test `gc_failed_sweep_does_not_advance_sentinel`); with it a persistently failing delete retries on every pull.
- `LANRelay.swift` at-least-once comments overstate delivery: the outbox retries send failures only, not an empty or failed drain.

ConvergenceKit comment-trim follow-ups:
- `CloudKitStateActor.recordOutbound` drops a row silently when the outbound authoriser throws (`try?`); it must report the error as Federation does.
- `OutboxEntry.isParked: Bool` is a stored Bool on a persisted row: the no-stored-Bool rule applies. `_ck_outbox` has no bitmap column, so the go-live upgrade adds an `Int64` bitmap and `is_parked` becomes its first bit (R-61); no new sync code may add a stored Bool meanwhile. `CloudKitStateActor.isEnabled` is in-memory actor state, not persisted: the rule does not apply.
- PushCycle logs `reclaimNeeded` and never runs the reclaim that SPEC §6 requires before the next push.
- Dead or test-only code: `Projection.isAllExcluded`, `CloudKitStateActor.ensureSyncMetaTable`, `SecretSyncKeychainRequest.accessGroup`; Rust `SyncError::ReenrollRequired` and `SlotExhausted` never raised.
- Change and review labels in test names and string literals; a @Test string naming the removed `strippedChange`.
- Rust `family_mismatch_rejected` never calls `pair()`.
- Comments not yet verified: ConvergenceScenarios tombstone rationale, RecoveryRotationTests ~910-924, SlotRecordMapping record-name rule.
- Typos: "ScoranoumQ1Kit", `networkErrorMapsTranportFailure`; dead `_ = (engineA, engineB)` bindings.

ConvergenceKit code gaps from comment-review-1016 (comments already corrected to the code):
- The engine never registers HostedRelay at enable; `register` lets a raw transport error through instead of transportFailure.
- Skew-held records evicted at the 512 cap are lost until the sender rewrites the row; the go-live upgrade decides: add a re-fetch or state the loss in the SPEC.
- `LANRelayIdentityFactory.makeEphemeralIdentity` throws notImplemented: LANRelay has no production TLS identity.
- `SyncConformanceRunner` is empty: the shared conformance runner does not exist.
- `ExternalBootstrapFreshnessAnchor` has no production conformer; decide at go-live whether one is needed.
- Federation peer revoke and key rotation are deferred by SPEC B-7; the deferral stands until go-live.
- Estate identity re-key (R-219), both ports, with B-7's rotation: an estate whose identity key is gone (a deleted Rust key file, a Swift device-only Keychain item left behind on a new Mac, a public key Rust minted before R-219) cannot sign until it is re-keyed, and nothing re-mints it today. The re-key also settles the identity algorithm: LOCUSKIT_SPEC B-17 and the code use Ed25519, ADR-013 names ECDSA P-256.
- Copied estate database (R-219, audit note): a copy keeps its estate UUID, so on the same machine and user it finds the same `<estate UUID>.key` and signs as the same estate. The go-live re-key gives a copy its own identity. Nothing is built now; federation is not in use.

ConvergenceKit CloudKit cycles (ConvergenceKit ruling on GLK p14, the p14 ConvergenceKit race ruling):
- `push()` and `pull()` are not single-flight; the actor is reentrant at every await. Overlapping pushes read the same unclaimed outbox batch and send it twice. Overlapping pulls can move `serverChangeToken` backwards. The pull-then-save window is no longer bounded by one round trip. Fix: a single-flight guard on the actor, where a second caller awaits or coalesces, and a change token that only moves forward. Add GLK's scenario as a regression test: debouncers off, B writes a newer HLC, A deleteSyncs, re-inserts and pushes, and B pulls and holds A's result. Not shown to cause the P14 signature.

mootx01 (2026-10-16):
- A daemon federation test (inbound bits) is red: a peer's expunge of a drawer with everAccepted set here, pulled through DaemonFederationService, is not refused and counted (expected conflicts == 1, pulled == 0). Predates comment-trim. Intermittent: fails in full mootx01 Swift runs, passes alone; look at timing or ordering in the async push/pull. Marked withKnownIssue.

ConvergenceKit reconciliation (R-255):
- Neither backend walks the store at enable, so rows held before the first enable, writes while disabled, a write whose observer never ran, and their deletes and derived retractions never leave the device. Every enable reconciles each outbox with the store before its first push (ConvergenceKit B-19, both ports, with GeniusLocusKit for derived rows).
- The outboxes are fed from the in-memory observe stream, so a change committed but not yet observed is lost if the process dies, and a write by another process is never seen. Sync feeds from a PersistenceKit change journal written in the write's own transaction (R-256 item 2).

GeniusLocusKit (code review):
- Rows merged through `DerivationSyncStorage.merge_shard` bypass the sync outbox, so they never leave the device.

PersistenceKit (comment review 2026-10-16):
- NLTagger federation enforcement described in comments (`NovelTokenTaggerChoice.swift:19-26,66-67`, `rust/src/storage.rs:18-22,35-41`) does not exist; today it is caller discipline only. Build it, or state caller discipline as the contract, at go-live.

Embedded hosts (K-692):
- The iOS app embeds the estate and the CloudKit engine in-process (`MootSyncDriver.swift`, `EstatePlatformCapability.embeddedOnly`) and has no `mootx01 upgrade`, so under R-285 and R-287 it has no conversion vehicle: an older-stamp estate is refused, and S-123's HLC repair has no caller there. Before an iOS build that holds an estate ships, the upgrade steps are exposed as a library entry in the mootx01 upgrade module that an embedded host runs before it opens an estate; the code stays in the upgrade module (R-286 items 1-2), and the app only calls it.
