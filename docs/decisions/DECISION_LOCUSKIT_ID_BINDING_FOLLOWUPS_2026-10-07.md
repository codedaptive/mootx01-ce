---
title: LocusKit id binding, follow-ups from the Swift PostgreSQL id binding
version: 0.3.2
status: open
date: 2026-10-26
description: "Items found while binding Swift LocusKit ids on PostgreSQL: the cross-port id letter case, ConvergenceKit's sync row identity on PostgreSQL, the federation peer id, a drawers read that accepts only a uuid, and a regression gate. F-1, F-3, F-4 and F-5 are resolved by the both-spellings id lookup; F-2 (R-2), F-6 and F-7 are open."
---

# LocusKit id binding: follow-ups

A Swift LocusKit estate opens and runs on PostgreSQL: every LocusKit id binds as
the text its TEXT column stores (`TypedValue.idText`, LOCUSKIT_SPEC 3.63.0 § ID binding). These items were found
alongside that binding and are outside it.

## F-1. Cross-port id letter case (resolved: R-1 A)

Swift writes LocusKit ids uppercase (`UUID.uuidString`); Rust writes node ids lowercase (`Uuid::to_string`,
`node_store.rs`). Rust's node reads match both cases (`uuid_eq`); Swift's id probes bind the uppercase form only
(except `resolveNodeNames(preservePhysicalUUIDSpellings:)`). A node row Rust wrote is therefore not found by a Swift
id lookup, on SQLite and on PostgreSQL. PERSISTENCEKIT_SPEC I-28: storage never merges spellings.

- **A (recommended by the review):** a change giving both ports one named, public id-predicate helper that matches both
  spellings (Swift twin of `uuid_eq`, Rust `uuid_eq` made public), used by every Swift id probe and by GLK in both
  ports. A query-level tolerance; stored identity is unchanged.
- **B:** Rust writes uppercase. Fixes new rows only; existing lowercase estates need an id rewrite across every
  string cross-reference.
- **C:** leave it, with a recorded ruling that cross-port estate opening is unsupported.

## F-2. ConvergenceKit sync row identity binds a uuid on PostgreSQL (open: R-2)

`SyncRowIdentity.predicate` (Swift SyncTypes.swift) is `.in(pk, [.uuid(rowKey), .text(upper), .text(lower)])`;
Rust `federation.rs` `apply_record` builds the same list. On PostgreSQL each value is its own parameter: the uuid
one fails against a TEXT primary key (`text = uuid`), and the text ones would fail against a UUID primary key.
`SyncRowIdentity.primaryKey` / Rust's `unwrap_or(TypedValue::Uuid(..))` write a uuid into a TEXT key for a legacy
sparse record, which PostgreSQL assignment-casts to lowercase. Callers: FederationSyncEngine, ApplyInbound,
PullCycle (Swift); federation.rs (Rust). The predicate is shared by every synced table, so the fix needs the
primary-key column's declared type at the predicate, in both ports, with a live PostgreSQL federation gate.

## F-3. `_fed_peers.peer_id` bound as a uuid against TEXT (resolved: R-3 A)

apps/mootx01 `DaemonFederationService` binds `.uuid(peerUUID)` on upsert and delete against `_fed_peers.peer_id`,
declared TEXT (ConvergenceKit FederationSyncEngine). Same defect class on PostgreSQL if the daemon's federation store
can be PostgreSQL; not verified either way.

## F-4. A drawers read accepts only a uuid id (resolved: R-3 A)

LocusKit `SensitivityFilteredStorage.retractAndLowerCeiling` requires `case .uuid` in `drawers.id`, a TEXT column
written as `.text` everywhere. On SQLite and PostgreSQL the read returns `.text`, so the first drawer above the new
ceiling throws `missingRowIdentifier`; only an in-memory store holding a `.uuid` passes. Not run; pre-existing.

## F-5. Regression gate and cache note (resolved: R-3 A)

- A non-live gate against a `.uuid` bound to a LocusKit id column (a source scan over LocusKit and GLK `Sources/`
  in both ports). Today only the env-gated PostgreSQL case catches one: SQLite and in-memory accept it.
- A comment at PersistenceKit `CachingRowStore.extractKey` saying why a UUID-shaped text key is not fast-pathed:
  two spellings of one UUID derive one RowKey, so a text-keyed cache could return the other spelling's row.

## F-6. One id stored as two rows (open; constrains R-2)

Before the shared lookup, two rows holding one UUID in two spellings were each invisible to the other port. Now a
lookup finds both. Sources: an upsert keyed on the writer's exact spelling (GLK `grants`, the daemon's `_fed_peers`
before the both-spellings lookup removed the other spelling first), and ConvergenceKit sync (F-2), which can insert a
second row instead of applying onto the first. What the lookup change does: GLK `get` answers with the stricter grant copy
and a debit never raises a copy's budget (GENIUSLOCUSKIT_SPEC I-9b); the lineage reads exclude their own row in every
spelling; the daemon removes a peer's other spelling before its upsert. Still open: `NodeStore.getNode` (`limit 1`)
returns whichever node copy the backend yields first; updates through `idEq` write every copy. Requirement on R-2: a
synced row is applied onto an existing row held under either spelling, never inserted as a second row.

## F-7. Drawer-id lookups match one spelling (open; ruling R-ARIA-SPELLINGS)

Drawer-id lookups by caller-held text match it exactly. That holds only while drawer ids travel verbatim, and they do
not: Rust ARIA `link` and `move_memory` (`AriaMcpKit/rust/src/v2/memory_mutations.rs` ~684, ~692-700) look drawers up by
`Uuid::to_string` (lowercase), so on a Swift-written estate they report not-found, and `link` writes the lowercase
spelling into `tunnels.sourceDrawerId` / `targetDrawerId`. Recommended (architecture review): every lookup on any LocusKit or GLK id
column goes through the shared lookup (a non-UUID text still matches exactly), together with moving ARIA's own
spelling helpers (Swift `AriaV2ArgumentDecoder.storageIdentitySpellings`, Rust `storage_identity_spellings` and the
hand-rolled `[canonical, canonical.to_uppercase()]` sites) onto `LocusID` / `id_binding`, as the next change.

## Resolution (2026-10-07)

- **F-1 (R-1 A).** One public id lookup in both ports: Swift `LocusID` and `StoragePredicate.idEq` / `idIn`
  (LocusKit IDBinding.swift), Rust `locus_kit::id_binding` (the private `uuid_eq` is gone). Every node-reference
  lookup in both ports and GeniusLocusKit's id lookups in both ports use it; writes keep each port's spelling. The
  premise that Rust read both cases held for NodeStore only: Rust's drawer-store, roll-up and container reads were
  single-spelling too and now use the lookup. `preservePhysicalUUIDSpellings` is removed; name resolution answers
  under the caller's spelling. LOCUSKIT_SPEC 3.69.0 § ID binding.
- **F-3 (R-3 A).** The daemon writes `peer_id` as `.idText` (the uppercase text ConvergenceKit's `persistPeer` writes)
  and removes a peer by either spelling (Rust ConvergenceKit writes lowercase).
- **F-4 (R-3 A).** `retractAndLowerCeiling` names a `.text` row id by `RowKeyDerivation.deterministicRowKey`, the key
  the outbound sync path derives (the UUID for either spelling, the derived key for a non-UUID id), or takes a
  `.uuid` as is; only a missing or empty id is refused with `missingRowIdentifier`.
- **F-5 (R-3 A).** A source scan in each port (`IDBindingSourceScanTests`, `tests/id_binding_source_scan.rs`) over
  the production sources of LocusKit, GeniusLocusKit and the mootx01 app fails on a `.uuid` / `TypedValue::Uuid` bind
  and on a single-spelling lookup of a node-reference column or `grants.id`, with planted cases. The
  CachingRowStore `extractKey` comment, both ports, says why a UUID-shaped text key is not fast-pathed.

## Changelog

- 0.1.0 (2026-10-07): opened.
- 0.2.0 (2026-10-07): F-1, F-3, F-4 and F-5 resolved by the both-spellings id lookup; F-2 stays open (R-2).
- 0.3.0 (2026-10-07): F-6 and F-7 opened; F-4 and F-5 resolutions restated.
- 0.3.1 (2026-10-13): Changelog wording: process references removed. No contract change.
- 0.3.2 (2026-10-26): Team-process words reworded for publication (K-722).

