---
title: ConvergenceKit Specification
version: 8.0.0
status: active
date: 2026-12-28
description: "Behavioral specification for ConvergenceKit: invariants, conformance requirements, and the contract it guarantees."
spec_type: kit
authors: MOOTx01 maintainers
relates_to:
  - CONVERGENCEKIT_INTERFACE.md
  - CONVERGENCEKIT_PLAYGROUND_RULES.md
  - PERSISTENCEKIT_SPEC.md
  - SUBSTRATELIB_SPEC.md
  - GENIUSLOCUS_ARCHITECTURE_SPEC.md
purpose: |
  ConvergenceKit is the optional sync layer for the substrate. It
  replicates PersistenceKit row mutations across device or perimeter
  boundaries behind a single `SyncEngine` protocol, with three
  backends: None (the local-first default), CloudKit (Apple-ecosystem
  device-to-device), and Federation (Ed25519-authenticated
  estate-to-estate). Its only consumer protocol is PersistenceKit's:
  a kit declares which tables sync via a `SyncManifest`, and sync
  flows as table-level replication. The companion INTERFACE document
  carries the signatures that satisfy this contract.
---

# ConvergenceKit Specification

## § 1: What this package is

ConvergenceKit replicates PersistenceKit operations across device or
perimeter boundaries. A consumer declares which of its tables sync,
which zone they belong to, and how conflicts resolve, all through a
declarative `SyncManifest`. ConvergenceKit observes the local
PersistenceKit through its `StorageObserver`, ships outbound changes
over a backend transport, and applies inbound changes back through the
receiver's PersistenceKit `rowStore`: which fires `StorageObserver`
naturally on the receive side, so downstream watchers wake without
knowing sync exists. The Federation backend's transport is pluggable
behind a `Relay` abstraction (INTERFACE § 2 and § 7), so a hosted SyncServer can
replace the in-process relay without engine changes.

The wire unit is a single PersistenceKit row mutation tagged with a
hybrid logical clock (HLC), schema version, and kit ID. The receiver
decodes it, checks kit and schema agreement, and applies it under the
table's declared conflict policy. PersistenceKit's own constraints
(primary keys, the audit log's idempotent `(eventID, hlc)` compound
key) produce convergence; ConvergenceKit adds no independent CRDT
mathematics of its own.

This package is a **Kit**: it manages lifecycle and state. A
`SyncEngine` instance holds enable/disable state, an observation task
set, a pending-outbound queue, subscriber continuations, and (for
CloudKit) a server change token. Sync is optional and never assumed:
the default backend, `None`, makes every operation a successful no-op
so the substrate runs local-first with no sync code paths active.

## § 2: Scope

This specification defines:

- The `SyncEngine` lifecycle: `enable` / `disable` / `push` / `pull` /
  `subscribe` / `state`, and their ordering and idempotency rules.
- The `SyncManifest` declaration model: synced tables, replication
  direction, conflict policy, kit ID, schema version, zone identifier.
- The `SyncRecord` wire format and the discriminated `SyncValueMap` /
  `SyncValueBox` encoding of PersistenceKit `TypedValue`.
- The five conflict policies and their apply-boundary semantics.
- The three backends (None, CloudKit, Federation) and what each
  promises.
- Federation peer identity (Ed25519) and the hyperplane-family pairing
  handshake.
- The conceptual error model (`SyncError`).

This specification does NOT define:

- API signatures: those live in `CONVERGENCEKIT_INTERFACE.md`.
- Storage, row stores, the audit log, `TypedValue`, `TableChange`, or
  `StorageObserver`: those are PersistenceKit's
  (`PERSISTENCEKIT_SPEC.md`).
- The HLC and `Fingerprint256` primitives carried on the wire: those
  are SubstrateLib's (`SUBSTRATELIB_SPEC.md`).
- Cross-estate access policy, grants, and multi-estate routing: those
  are an access-surface concern (aria-mcp), per invariant I-13.

## § 3: Position in the kit family

```
SubstrateTypes      PersistenceKit
   ▲      ▲              ▲
   │      └──────┬───────┘
   │             │
   └──────  ConvergenceKit  (core: protocols + types + wire format,
                 ▲           SecretSync contracts)
     ┌───────────┼────────────┬──────────────────┐
   None       CloudKit     Federation      AppleSecurity
                 ▲          (backend targets)  (SecretSync crypto/custody:
                 │                              CryptoKit + Security)
                 │
   MootProductIdentity ◄── AppleSecurity, CloudKit, Federation
                 │
            consumers compose
            ConvergenceKit + PersistenceKit
            (GeniusLocusKit, CorpusKit, AriaMcpKit, the apps)
```

**Depends on:** SubstrateTypes (HLC, `Fingerprint256`, `HLCGenerator`),
PersistenceKit (`Storage`, `TableChange`, `TypedValue`,
`StorageObserver`, `StorageEvent`). The `ConvergenceKitAppleSecurity`,
`ConvergenceKitCloudKit` and `ConvergenceKitFederation` targets also
depend on MootProductIdentity. `ConvergenceKitAppleSecurity` carries the
SecretSync crypto and custody layer over the CryptoKit and Security system
frameworks. The Federation backend additionally depends on swift-crypto
(Ed25519 via `Curve25519.Signing`).

**Consumed by:** any kit that composes PersistenceKit and wants
replication. A consumer declares a `SyncManifest` and selects a backend;
it does not call the substrate-internal sync paths procedurally. The
present consumers are GeniusLocusKit (the derived manifest and sync
composition), CorpusKit (a chunk-table manifest), AriaMcpKit, the
`apps/mootx01` daemon (through `MootDaemonFederation`) and the
`apps/Mootx01-App` application (through `MootGateway`, `MootProGateway`
and `MootProUI`). ConvergenceKit is a foundation peer of PersistenceKit,
not a layer above the substrate kits.

**Integration note, authorized caller:** in any split-process
architecture the process that holds the `Storage` handle is the authorized
ConvergenceKit caller, the only one that may call `enable`, `disable`,
`push`, `pull`, `subscribe`, or `nudge`. In the macOS App configuration this
is the resident daemon (not the GUI process). A GUI courier that forwards
user intent over an IPC boundary does not hold the `Storage` handle and must
not call the engine methods directly. A second process calling `enable` on
the same estate would violate the one-writer invariant and is an integration
error. The `SensitivityFilteredStorage` wrapper is mandatory at the call site
of `enable`: the daemon must wrap the raw `Storage` before passing it to the
engine. The same holds in Rust:
`locus_kit::sensitivity_filtered_storage::SensitivityFilteredStorage`
supplies both the inbound ceiling and the outbound filter over
`InboundSyncStorage`, as Swift's does (S-290). No Rust product path enables
an engine today. A Rust sync engine must not be built on this wrapper until
both Rust prerequisites hold (K-821; LOCUSKIT_SPEC § INBOUND_DEVICE_LOCAL_BITS, the
Rust bullet): PersistenceKit's observer API reports a dropped consumer, and a
Rust site gate traces the engine's storage to the ceiling. Until the second
holds, LocusKit's conformance test refuses any Rust product source outside
ConvergenceKit and the integration-test directories that names
`FederationSyncEngine`.

## § 4: Invariants

**I-1 (enable-before-use):** `push`, `pull`, and `subscribe` require a
prior successful `enable`. Calling them while disabled raises
`notEnabled`. A second `enable` without an intervening `disable` raises
`alreadyEnabled`.

**I-2 (disable idempotency):** `disable` always succeeds, may be called
when already disabled, and tears down all observation tasks, subscriber
continuations, and pending-outbound state. Teardown of the observation
tasks is cooperatively cancelled and then awaited to completion on both
ports (Swift: each observer task is cancelled and its value awaited, and the
drain debouncer and poll scheduler are awaited too; Rust: each worker is
joined) before `disable` returns, so no
write observed after `disable` can land in the outbox: the disable
boundary is deterministic on both ports. A capture already running when
`disable` starts, including its outbound authorizer call, completes before
`disable` returns and appends only through the fenced transaction; `disable`
therefore does not return while an outbound authorizer is suspended. After
`disable` returns with no `enable` queued behind it, `state` is `disabled`.

On one engine, `enable` and `disable` take effect one at a time, in the order
they reach the engine: a call that arrives while another is in flight waits for
it to finish, then runs. An `enable` queued behind an in-flight `disable`
leaves the engine enabled under its manifest if it succeeds (disabled if it
throws); a `disable` queued behind an in-flight `enable` leaves it disabled.
Between two `enable` calls without a `disable`, if the first succeeds the
second raises `alreadyEnabled` (I-1). A queued call waits as long as the call
ahead of it: `disable` waits for an observer held by the outbound authorizer
and, on CloudKit, for a poll pull in flight, so a hook that runs inside
`enable`, `disable` or a CloudKit poll pull must not call either on the same
engine. Rust serialises the same way through its exclusive borrow of the
engine.

Releasing an enabled Federation engine (`FederationSyncEngine`) without
calling `disable` also stops its observation: the Rust port's `Drop` sets
the observer stop flag and joins the worker threads except the one running
the drop (bounded by the 100 ms tick), and the Swift port cancels its
observer tasks without awaiting them. Releasing an enabled CloudKit engine
(`CloudKitSyncEngine`) without calling `disable` cancels its storage-observer
tasks without awaiting them. When started with `enablePolling`, release also
ends its poll scheduler's loop and cancels its pending sleep without awaiting
it. Release does not replace `disable`, which is unchanged and remains
the only deterministic boundary for
"no write reaches the outbox after this returns" on both ports.

**I-3 (apply-through-storage):** inbound changes are applied only
through the receiver's PersistenceKit `rowStore`. ConvergenceKit never
mutates storage by a side channel; the receive-side `StorageObserver`
fires as a consequence of the apply, waking downstream watchers.

**I-4 (kit and schema gate):** an inbound record is accepted only if its
`kitID` matches and its `schemaVersion` is compatible with the receiver's
manifest. A `kitID` mismatch is `kitMismatch` and rejects the record as a
conflict. A `schemaVersion` mismatch is directional: a record whose version
is **strictly newer** than the receiver's is held in the persistent pending-skew
queue (`_ck_pending_skew` / `_fed_pending_skew`) rather than rejected: it is
not counted as a conflict, and it is replayed from the queue during the next
`enable()` call after the receiver's schema migrates to the matching version
(see B-10). A record whose version is **strictly older** than the receiver's is
rejected as a `schemaMismatch` and counted as a conflict; applying it would
overwrite newer-schema columns with missing-field defaults. Equal `schemaVersion`
is the normal accept path.

**I-5 (direction honoured):** for a table declared `pullOnly`, local
changes are not shipped on `push`. For a table declared `pushOnly`,
inbound changes for that table are skipped on `pull`. `bidirectional`
ships and accepts both ways.

**I-6 (HLC determinism):** when an outbound change carries no HLC of its
own, the engine mints one through `HLCGenerator.send(now:)`, taking the
clock as an explicit parameter. The engine never fabricates an HLC from
an inline `Date()` with a colliding node ID; the single wall-clock read
is isolated to one auditable `nowMillis()` method per backend. Each pull cycle
reads the clock once, at its start, and passes that instant to the pending-skew
queue (B-10); the queue never reads the clock itself. When the generator
refuses (its last stamp has no representable successor), no HLC is invented: an
observer withholds the change (B-19) and a push or re-mint fails with
`hlcCounterExhausted` (Rust `HlcCounterExhausted`, § 6).

**I-7 (Federation authentication):** every Federation message is signed
with the sender's Ed25519 key at `push` and verified at `pull`. A
message that fails signature verification is rejected and counted as a
conflict; its records do not apply.

**I-8 (per-estate identity):** a Federation identity is per-estate, not
per-device or per-user. Two estates on the same device hold distinct
keypairs and do not implicitly trust each other across the federation
channel. The keypair is persisted in the `_fed_identity` side table (v4
schema) and survives disable/enable and process restart; a fresh keypair
is minted only on first enable of a new estate.

**I-9 (federation is not substrate):** ConvergenceKit replicates rows;
it does not itself decide cross-estate access. Multi-estate access
policy is mediated by the access surface (aria-mcp), per architecture
invariant I-13.

**I-10 (no-echo):** An inbound sync apply never re-enters
the outbox. The mechanism is a PersistenceKit-stamped change origin:
`TableChange` carries an `origin` field (`local | syncApply`), stamped
at write time. ConvergenceKit's outbound observer discards events where
`origin == syncApply`. Consumer-visible guarantee: hook-observed writes
and local writes always carry `origin == local` and are never discarded by
this mechanism. The one exception is a local write to a key that an expunge
fence names (B-19): its outbound entry is never appended, and the local write
itself still commits.

*Implementation note:* The mechanism is now
implemented and passing tests. `PersistenceKit.RowStore` exposes `insertSync` /
`upsertSync` / `deleteSync`; ConvergenceKit's `applyInbound` calls these paths
(both CloudKit and Federation backends). The CloudKitStateActor and
FederationStateActor `recordOutbound` methods guard on `change.origin != .syncApply`.
Flipped to active after end-to-end live-device validation.

**I-11 (device slot identity):** HLC node IDs are
registry-assigned `(slot, epoch)` pairs. Slots 1–15 are assignable;
node 0 is permanently reserved (shipped code fabricated HLCs with node 0,
so no registry-assigned identity may be ambiguous against those historical
writes). A superseded epoch must not push: a device returning after eviction
holds a stale `(slot, epoch)` and receives `reenrollRequired` before any
of its records are applied. On re-enrollment, pending outbound entries are
re-minted with fresh HLCs under the new `(slot, epoch)` identity. A re-mint
appends no entry for a key that an expunge fence names (B-19), and it does not
recall a delivery made before a confirmation failure.

**I-12 (durable pipeline):** The outbound queue survives process death.
Outbox entries normally clear on transport confirmation; surviving entries
are retained on failure and retried on the next push cycle. Other removal
paths include the expunge drop (B-11), the push's fence filter (B-19), and
purges after inbound writes and tombstones (B-9). The fence filter deletes
entries of fenced keys and excludes them from that handoff; it does not undo
earlier handoffs. The fence rows themselves are durable (B-19). For
CloudKit: the server change token is persisted per zone and reloaded at
next `enable`. For Federation: the `_fed_outbox` SQLite side table
(both legs, side-schema v5) plays the same role: entries
written at observe time survive `disable()`/`enable()` cycles and process
restarts, and are drained by the next `push()` after re-enable.

**I-14 (declared artifacts versus local aggregates):** only manifest-declared
rows replicate. GLK owns derivation semantics and receiver acceptance;
ConvergenceKit transports rows without loading models or assigning quality ranks.
The production `DerivationTransferTables.manifest` declares source `drawers` and
`nodes`, `tunnels`, `diary`, `kg_facts`, `derivation_results`,
`derivation_result_parts`, `fact_derivation_bindings`,
`kg_fact_canonical_values`, `model_provider_registrations`, and
`derivation_work_claims`. Provider registrations and renewable claims use HLC LWW;
results and parts are immutable domain artifacts. `kg_facts`, bindings and
canonical values sync append-only: a row's first arrival is applied and a later
change to a row the receiver holds is not. A re-extraction that refreshes a fact
in place (GENIUSLOCUSKIT_SPEC § FACT_EXTRACTION_DUTY; LOCUSKIT_SPEC
§ FACT_EXTRACTION, Identity refresh) therefore syncs as a new audited version: the
new result and its artifact travel, and each receiving device, on accepting the
result, refreshes its own copy of the fact in place and records its own audit
entry. The refreshed columns never ride a review or withdrawal: those writes touch
only their own fields (the review bit, the state field), a refresh never writes
them, and neither kind of change is applied to a row the receiver already holds.
A source re-grade (a change to any access field of a source drawer: sensitivity,
exportability or trust; LOCUSKIT_SPEC § FACT_SOURCE_REGRADE) also syncs as a new audited version: the drawer row
travels, and each receiving device, at LocusKit's inbound seam, re-derives the
access fields of its own copies of that source's facts from the synced drawer, never
from a synced fact row, and records its own audit entry per fact. Each field becomes
the stricter of the synced drawer's and the fact's filed-access floor on the
receiver (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Floor). The floor is per field: only
the fields the fact was filed stricter than its source are floored, and every other
field follows the synced drawer both ways, so a relaxation from a peer, an
exportability-only change included, lowers a fact to the drawer's access except on
its floored fields. A derived row's first arrival records as its floor, field by
field, the stricter of the sender's floor (the row's floor bits, read only through
this rule, without their trust, and refused as the adjective is when not a tier or
secret and public) and the fields it is filed stricter than its held source on the
receiver; with no held source, the sender's floor, or none until the drawer lands,
which then records the same floor the drawer-first order does. A peer can add
floor fields, never remove the ones the receiver's arrival rule sets, and a row the
receiver already holds keeps its own floor. Devices that apply the same re-grades
therefore converge after a relaxation; the one case that stays stricter on the
receiver, fail-safe, is a fact that arrives after a tightening while the receiver
still holds its source as it was before, with its mirror (a fact filed under an
older, stricter source arriving where the source is held relaxed); tables sync on
their own, so these are not rare. A derived row's
first arrival takes the stricter of the access it was sent with and the access its
held source has on the receiver, so a fact filed by a peer that had not yet seen a
re-grade the receiver applied does not keep the older access, and a receiver's
older grade never loosens what the peer filed. A drawer that arrives after its
facts files them the same way. The seam refuses a drawer or derived row whose
sensitivity field is not one of the four tier raws, whose trust field is not a
declared trust raw (0-6), or that is secret and public together (I-22), and a
tunnel by the same rule, I-22 included; a column it reads sent
under another letter case is refused too. An upsert of a derived row the receiver holds is raised to its
floor and its held source's access (LOCUSKIT_SPEC
§ FACT_SOURCE_REGRADE, Refusals); the engine counts the refusal as a conflict and
skips the record, as it does any refused record. A row an estate stored with such
a value before the gate's legal values existed is mapped up to the next stricter
declared value by `mootx01 upgrade` on SQLite (forward-only on PostgreSQL), so it
syncs again.
Claims coordinate preferred work without promising exactly-once execution.
The expunge fence (B-19) is opaque to this rule: it names an application table
and a row key, and ConvergenceKit never reads a source identity or a Corpus
table to write or check it.

The sensitivity ceiling above the seam, the storage the engine holds, governs every
table that carries `adjectiveBitmap`, in both ports. These are drawers, tunnels,
kg_facts, proposals, associations and learned_references. Before
the seam reads a row, the ceiling refuses, in this order:
- an `adjectiveBitmap` sent under another letter case;
- one that is not an int or bitmap;
- one whose sensitivity is above the ceiling, where a sensitivity raw that is not one of
  the four tiers reads as secret (fail closed), so it is above every ceiling below secret;
- one off the tiers under the secret ceiling, with a trust above 6, or secret and public.

On proposals, associations and learned_references the ceiling is the only layer
that refuses: the seam reads none of them. An inbound tombstone deletes nothing when
any row it matches is held above the ceiling; the tombstone predicate names a UUID
and both its text spellings, so it can match one row per letter case. Swift
`SensitivityFilteredStorage` and Rust
`locus_kit::sensitivity_filtered_storage::SensitivityFilteredStorage` refuse the same
rows, by the shared case list `LocusKit/Tests/Conformance/sensitivity_ceiling_v1.json`
(27 cases and 10 tombstone cases). A tombstone keeps a held row whose sensitivity raw is off
the tiers under an elevated ceiling and deletes it under the secret ceiling.

Accepted-result pointers, reconciliation checkpoints, sessions and local corpus
aggregates (LSA/PPMI/NMF, centroids and caches) do not replicate. Request-local
reranking and compression are not general sync artifacts. Qualification results
and filing suggestions may transfer as declared derivations; receipt does not
apply a filing decision. Per-source Arctic transfer remains optional pending work.

## § 5: Behavioral contracts

**B-1 (None passthrough):** with the None backend, `enable` and
`disable` succeed trivially, `push` and `pull` return `SyncReceipt.empty`
(when enabled), and `subscribe` returns a stream that never emits and
finishes when the caller cancels. None is the local-first default.

**B-2 (receipt accounting):** a `SyncReceipt` reports `pushed`,
`pulled`, and `conflicts` counts for one cycle plus a completion
timestamp. `push` reports `pulled == 0`; `pull` reports `pushed == 0`.
A rejected or unverifiable inbound record increments `conflicts`, not
`pulled`. A record that a conflict policy declines to apply (the silent
rejections of B-4) is not a rejection in this sense: it counts as pulled.
For Federation, `pushed` counts unique outbox entries accepted by at least one
paired peer, and is 0 when none is accepted. Each entry is counted once even
when several peers accept it or a later peer's fence check removes it (B-19).

**B-3 (event stream):** `subscribe` yields `SyncEvent` values as
activity happens: `remoteChangesApplied(count:)` after a pull applies
≥1 record, `pushCompleted(receipt:)` after a push,
`peerConnected` / `peerDisconnected` for Federation pairing, and
`recordsHeldForMigration(count:)` when ≥1 future-schema record was held in
the pending-skew queue during a pull cycle, or when the skew queue is
non-empty after enable-time replay (B-10; Rust twin:
`SyncEvent::RecordsHeldForMigration { count: usize }`),
and `remoteWakeReceived` when a CloudKit silent-push notification is
received and consumed by the engine (emitted before the nudge() that
follows; CloudKit-only: never emitted by NoSyncEngine or
FederationSyncEngine). Closing the stream stops the subscription. The
CloudKit and Federation backends buffer the newest 256 events.

For Federation, a normally completed push with at least one paired peer emits
exactly one `pushCompleted(receipt:)` even when the decoded and authorized
batch is empty. A call with no paired peers returns an empty receipt without
a push-completed event or a last-push stamp.

**B-4 (conflict policy at the apply boundary):** the receiver applies
each inbound record under the table's `ConflictPolicy`:

- `lastWriterWinsByHLC`, on insert/update: reads the row's persisted
  sync HLC from the backend's sync-meta side table (`_ck_sync_meta` /
  `_fed_sync_meta`, written by every winning apply; the HLC does not
  live in the application row, see B-9); if the incoming HLC is
  strictly less than the stored HLC the record is silently dropped;
  otherwise the row is upserted and the side-table HLC is written with
  the incoming HLC so the next inbound comparison has durable state. On
  delete: a delete below the stored live HLC is silently rejected; a
  delete below a stored tombstone HLC (`is_deleted = 1`) applies, removing
  a row still present, and the larger of the two HLCs is kept; a newer or
  equal delete hard-deletes the row. In every applied case the delete
  persists in the side table as a tombstone entry (B-9), so stale inserts
  cannot resurrect the row. Both CloudKit and Federation implement this
  comparison. Within one pull, each record for a row gates against the sync
  HLC that earlier records for that row in the same pull left.
- `appendOnly`: upserts idempotently on the primary key (audit-log
  style); remote deletes are silently rejected unless the table explicitly
  sets `allowsTombstones` (B-16). Precisely, the apply is insert-if-absent,
  in both ports and every engine: a non-tombstone record for a row the
  receiver already holds is never written, whether its values are identical
  to the held row or differ from it. That apply returns normally, so the
  record counts as pulled, not as a conflict, and it is not logged; a
  newer-schema record held in the pending-skew queue (B-10) for a held row
  replays to a no-op and leaves the queue. A record for an absent row is
  inserted with a sync-tagged insert, never an upsert. If a local insert of
  the same key lands between the existence check and that insert, the insert
  fails with a duplicate-key error: the pull counts one conflict and nothing
  is overwritten, and during skew replay the held record stays queued and
  settles as a no-op at the next `enable`. A table that sets
  `allowsTombstones` keeps its HLC gate: an insert whose HLC is at or below
  the row's recorded sync or tombstone HLC is skipped, and remote deletes
  take the `lastWriterWinsByHLC` tombstone path above. Within one pull, each
  record for a row gates against the sync HLC that earlier records for that
  row in the same pull left; `remoteWins` and `localWins` have no such gate.
- `remoteWins`: upserts unconditionally; remote deletes execute without
  an HLC check.
- `localWins`: inserts only when no row currently exists for the key;
  remote deletes are silently rejected. A storage error from the existence
  check, a refusal included, is never read as "no row": the record is not
  applied, and the pull counts it as a conflict. The check is a read, not the
  write that applies the record, so its failure must never drop a held
  schema-skew record (B-10); both ports meet that (B-12).

For `appendOnly` and `localWins`, the existence read matches the payload's
primary key as well as the row key's UUID and its uppercase and lowercase text
spellings when the payload key is non-UUID text. A UUID value or 36-byte
hyphenated UUID text, in either case, leaves the predicate unchanged. This lets
a held non-UUID TEXT key be found, including during skew replay. On PostgreSQL,
a non-UUID text operand reaches a UUID-typed column only if a peer sends
non-UUID text for a UUID key; the read may fail as `transportFailure`, counting
one conflict and keeping a held record, where the insert would fail anyway.

**B-5 (wire fidelity):** `SyncValueMap` round-trips every PersistenceKit
`TypedValue` case across an encoder via a discriminated `SyncValueBox`,
so `null`, `bool`, `int`, `bitmap`, `float`, `text`, `blob`, `uuid`,
`timestamp`, `json`, `hlc`, `fingerprint`, and `array` survive
serialization. The `bitmap`-vs-`int` and `json`-vs-`blob` distinctions
are preserved by the discriminator tag.

A `timestamp` payload is epoch seconds written as a JSON number. Both ports
judge it on the exact decimal value of the literal as written, never on a
float. The exponent as written (leading zeros do not count) must have a
magnitude of at most 127, so `0e400` is refused although its value is 0. The
value must be an integer: `1000`, `1000.0`, `1e3`, `10e2` and `1000e-3` are
accepted, and `1000.5` is refused. Trailing zeros after the point are accepted
at any length, and there is no digit-count limit. The magnitude must not
exceed 2^53 (9007199254740992). `-0` and `-0.0` read as 0. At encode, both
ports refuse a magnitude above 2^53, Swift also refuses a non-finite value, and
a Swift `Date` encodes truncated toward zero to whole seconds, so the encoded
text is always an integer.

**Timestamp units.** The wire and `SyncValueBox` carry whole seconds. The Rust
`TypedValue::Timestamp` carries epoch milliseconds, so the Rust port converts
between the two; the Swift `Date` representation is unchanged. Outbound, the
Rust conversion from `TypedValue` to `SyncValueBox` (and `SyncValueMap`
`from_typed`) is infallible and divides milliseconds by 1000, truncating toward
zero. Inbound, the Rust conversion from `SyncValueBox` to `TypedValue` (`TryFrom`,
and `SyncValueMap` `into_typed`, which returns a `SyncResult`) refuses any seconds
value outside the inclusive range -2^53 to 2^53, on both signs, with
`SyncError::DecodingFailure`. The check runs before the value is multiplied by
1000; every accepted value therefore fits a 64-bit millisecond value, and nothing
is clamped, saturated, wrapped or replaced by a sentinel. Wire-decoded and
programmatic values share this range, and array and map entries are checked
recursively. Encode still refuses a seconds magnitude above 2^53, so a
millisecond value whose seconds exceed that bound fails at encode.

*Wire note:* `SyncValueBox.array` nesting is capped at depth 3
on both encode and decode in both the Swift and Rust legs. LocusKit's
actual usage is ≤2 (an array-of-scalars inside an array-of-rows); depth 3
gives one level of headroom. A record whose array payload exceeds depth 3
is rejected as a `decodingFailure` (counted as a per-record conflict, B-4
error table) on inbound; the encoder refuses to ship such a record outbound.
This cap is defense-in-depth against adversarial or corrupt payloads that
would otherwise exhaust the call stack on recursive decode.

**B-6 (CloudKit metadata):** the CloudKit mapper drives record mapping
from the manifest, not from per-entity hardcoding. Each table maps to
record type `kitID_tableName`; sync metadata travels in reserved fields
(`moot_sync_hlc`, `moot_sync_schema_version`, `moot_sync_kit_id`,
`moot_sync_column_hlcs`, `moot_sync_type_tags`, `moot_sync_deleted`).
The entire letter-leading `moot_sync_` namespace is reserved so future
metadata keys cannot collide with application columns. Leading-underscore
wire fields are prohibited because CloudKit treats them as system fields.

*Wire note:* columns declared in
`SyncManifest.encryptedContentColumns` are routed through
`CKRecord.encryptedValues` at encode time. All other columns remain on the
plaintext `CKRecord` channel. The `moot_sync_*` metadata fields and registry
(`_ck_*`) tables are always plaintext. The decode path performs dual-read:
`encryptedValues` channel is checked first; the plaintext channel is the
fallback for pre-migration rows. This is the zone-feed pull design
(`fetchZoneChanges`) that neutralises the server-side no-query restriction
on encrypted fields. No schema version bump: the empty-default preserves
byte-identical wire format for unencrypted tables. Federation twin: this
wire note is CloudKit-only (Swift only; no Rust leg is required).
Phase 2: the declaration is enforced at `CloudKitSyncEngine.enable()`
(`validateEncryptedColumns()` runs before zone setup so an invalid declaration
fails loud before any push occurs) and applied on every push via `PushCycle`,
which passes `manifest.encryptedContentColumns[tableName]` to `CKRecordMapping.record(...)`
so declared columns never reach the wire in plaintext.

`SyncManifest.hlcWireRepresentation` defaults to `.legacyPacked`. The derived
manifest explicitly uses `.fullWidthV2`: row, tombstone and typed-column HLCs
travel as the 16-byte `HLC.wireBytes` representation. Decode rejects mixed or
malformed representations. Federation JSON already carries full-width
`PackedHLC` components. The following compact layouts describe the legacy wire
and backend packing paths; neither replaces the explicit full-width directive:

1. **`CKRecordMapping.packed()`: CloudKit wire format (physical MSB):**
   `physical(48b)<<16 | logical(12b)<<4 | node(4b)` packed into one
   sortable `Int64`. The physical time occupies the high 48 bits so
   CKRecord fields sort chronologically by bare integer compare. The
   node ID occupies the low 4 bits, which limits the assignable node
   range to 1–15 (node 0 permanently reserved) as enforced by the slot
   registry (B-13). Used only inside `CKRecordMapping.packed()` and
   `CKRecordMapping.unpacked()`, and for the `moot_sync_hlc` CKRecord field
   under the `.legacyPacked` wire representation. Local CloudKit side tables
   do not persist this packed value as their authoritative HLC: since
   `CKSideSchema` v10 every carrier stores the full-width 16-byte
   `HLC.wireBytes` in a BLOB column (`sync_hlc_wire` on `_ck_sync_meta`,
   `hlc_wire` on `_ck_outbox`, `col_hlc_wire` on `_ck_sync_meta_cols`). The
   legacy packed `Int64` columns are retained under the additive-migration
   rule but are no longer read.

2. **`SubstrateTypes.HLC.packed`: compact federation/fingerprint form
   (node MSB):**
   `node(8b)<<56 | logical(16b)<<40 | physical(40b)` packed into a
   `UInt64`. The node ID occupies the top 8 bits; the 40-bit physical
   field covers ~34 years of millisecond timestamps. It is the form of the
   Federation outbox's legacy `_fed_outbox.packed_hlc` column, which is
   retained but no longer read, and of SubstrateLib's tier-contribution
   fingerprint path (cookbook § 12.3). Defined in
   `SubstrateTypes/Sources/SubstrateTypes/HLC.swift`.

These two layouts are intentionally different: the CKRecordMapping
layout is optimised for CloudKit sortability (physical MSB); the
SubstrateTypes layout is optimised for compact node-ID addressing in
the 8-bit range (node MSB). Neither is the authoritative local HLC store.
Since `CKSideSchema` v10 and the Federation side schema v7, every side-table
HLC carrier in both backends persists the full-width 16-byte `HLC.wireBytes`
(CloudKit: `sync_hlc_wire`, `hlc_wire`, `col_hlc_wire`; Federation:
`sync_hlc_wire` on `_fed_sync_meta`, `col_hlc_wire` on `_fed_sync_meta_cols`,
`hlc_wire` on `_fed_outbox`), and every local HLC comparison reads those
columns. No cross-format integer comparison ever occurs.
The CloudKit test harness has two private extractor helpers:
`p4m3NodeIDOf` (`SlotFencingScenarios+EpochFence.swift`) decodes an outbox
entry's full-width `HLC(wireBytes:)` and reads its node ID, and
`ckRecordNodeIDOf` (`SlotFencingScenarios+Reenrollment.swift`) reads the
node ID from the low 4 bits of a CKRecord's packed `moot_sync_hlc` value
(CKRecordMapping layout).

**B-7 (Federation pairing):** two estates pair through a two-message
Ed25519 signed handshake:

1. **Proposal:** the proposer constructs a `PairingProposal` carrying its
   Ed25519 public key, the proposed `HyperplaneFamilySpec` (seed +
   dimension), and a 16-byte cryptographic nonce. The proposer signs the
   canonical `proposalSigningBytes` encoding (proposer key || seed LE u64 ||
   dimension LE u32 || nonce) with its Ed25519 private key and delivers the
   proposal + signature to the accepter via `acceptPairingProposal`.
   The dimension is a `u32` on the wire. Both ports refuse a decoded
   `dimension` outside `0...4294967295` (Rust by its `u32` field, Swift by
   a range check in `HyperplaneFamilySpec`'s decoder), before any signing
   bytes are computed.

2. **Acceptance:** the accepter verifies the proposer's signature using
   `proposal.proposerPublicKey` / `proposal.proposer_public_key`. On
   success, the accepter signs the same `proposalSigningBytes` with its
   own key and returns a `PairingAcceptance` (accepter public key, accepted
   family, signature-of-proposal).

3. **Proposer verification:** the proposer verifies (a) the accepter's
   signature using the known-peer public key, (b) `acceptedFamily ==
   proposedFamily`. Failure on either check → `authenticationFailed`; no
   peer is registered.

Both sides call `pair()` symmetrically, so each holds the other in its
paired-peer registry. After a successful pair, the peer is written to the
`_fed_peers` side table (added at Federation side-schema v6): columns `peer_id` (deterministic
UUID from first 16 bytes of public key), `public_key` (BLOB, 32 bytes),
`family_seed` (INT), `family_dimension` (INT), `paired_at` (TEXT ISO8601).
`enable()` reloads `_fed_peers` into the in-memory peer list so pairing
survives process restart and estate reopen without re-calling `pair()`.
The `_fed_peers` write comes first: a side that holds its storage persists
the peer before it registers it or emits `peerConnected`. A failed write
fails the pairing in both ports with nothing registered and no event (Swift
throws the storage error, Rust returns `TransportFailure`: R-308, § 6).

Pairing rides a `Relay` transport abstraction (INTERFACE § 2 and § 7): the
in-process `FederationRelay` is the local-and-test implementation; a hosted
HTTPS/gRPC SyncServer relay is a drop-in `Relay` conformer requiring no
change to the engine. All signing uses the persistent estate identity loaded
via `loadOrMintIdentity`/`load_or_mint_identity` (I-8): envelopes
signed before the first `enable()` are not possible.

**Deferred:** peer revocation and key rotation are deferred to a future
mission. There is no `revoke()` or key-rotation path in v1.0. An estate
that wishes to unpair must drop its `_fed_peers` row directly and call
`disable()` + `enable()` to reload the registry. This posture is documented
here so consumers are not surprised; it is not a TODO for the current
version.

**B-8 (fieldLevelLWW):** `ConflictPolicy.fieldLevelLWW` applies
last-writer-wins at the column grain using per-column HLCs. Shipped in
`ConvergenceKit` v1.2.

- **Wire format:** `SyncRecord` carries an optional `columnHLCs:
  ColumnHLCMap?` field, a `{entries: {colName: PackedHLC}}` JSON wrapper.
  Federation JSON preserves a present empty map in both ports; CloudKit writes
  `moot_sync_column_hlcs` for every present map, empty included. A malformed
  peer map is never treated as omitted: CloudKit decode throws `decodingFailure`
  and quarantines the record as one conflict; a Federation `SyncRecord` with a
  malformed map fails to decode. Corrupt column-HLC blobs in an engine's own
  durable outbox are outside this guarantee (B-12).
- **Capture:** both ports stamp `TableChange.changedColumns` intersected with
  the columns present in `values`; if `changedColumns` is absent, every present
  value column is stamped. PersistenceKit update bodies carry the full
  post-update row (S-245), but may supply nil `values` when pairing is uncertain.
- **Apply (S-306):** an omitted map uses row-grain LWW at `SyncRecord.hlc`.
  For a present map, empty included, each body column is judged against the
  local column HLC (`_ck_sync_meta_cols` or `_fed_sync_meta_cols`):
  1. A local HLC with no incoming map entry: do not apply the column.
  2. A local HLC and an incoming entry: apply iff the incoming HLC is at least
     the local HLC.
  3. No local HLC: apply the column. Persist only incoming map entries as
     column HLCs, never the row HLC for an unmapped column.

  An absent row is created whole from the full body. Any leftover column HLCs
  must be cleared before merging; with a present map only its entries are
  stamped. For an existing row, when some body columns do not apply, the sync-tagged upsert
  includes their current local values, read inside the apply transaction,
  alongside the applied columns and primary key. This decision read propagates
  errors as `transportFailure`, never as row absence.
- **Tombstone interplay:** an incoming delete beats local field edits
  only when the tombstone HLC is >= ALL local column HLCs. If any local
  column HLC is strictly higher, the row was edited after the delete:
  the edit wins (`FieldLWWMerge.tombstoneWins`).
- **Outbox coalescing:** when a newer Federation entry for the same (table,
  row) replaces an older entry and both payloads carry column maps, the kept
  payload's map takes the per-column maximum, as CloudKit's outbox does.
  Otherwise the newer payload is kept as is, including a body-less update.
- **Array and blob columns** are atomic whole values: no sub-field
  addressing. Concurrent writes to the same column lose the lower-HLC
  side. Use `appendOnly` tables for append-safe array semantics.
- **Rust parity:** `ColumnHLCMap { entries: BTreeMap<String, PackedHLC>
  }` in `rust/src/record/column_hlc_map.rs`; field `column_hlcs: Option<ColumnHLCMap>`
  on `SyncRecord`; wire contract byte-identical per C-8.
- **Side-schema version:** `CKSideSchema` bumped v3 → v6 (v4/v5
  earmarked for device-identity and pending-skew tables). Migration adds
  `_ck_sync_meta_cols` table and `column_hlcs BLOB` column to
  `_ck_outbox`. `FederationSyncEngine` side-schema bumped v1 → v2 to
  add `_fed_sync_meta_cols`.

**B-9 (tombstoned deletes):** Deletes are typed tombstone
records applied through the LWW gate. The tombstone HLC persists in the
side table after a hard-delete on both backends (`_ck_sync_meta` on
CloudKit, an equivalent side-table entry on Federation) so a stale
insert for the same `(table, rowKey)` under an HLC-gated policy cannot
resurrect a deleted row, including a row deleted earlier in the same pull
batch.
A delete the storage refuses or fails (1.22.0) is not
applied: the error leaves the apply, the transaction that holds the delete
and the tombstone HLC commits nothing, and the pull counts the record in
`conflicts` (B-2). The refusal that matters is LocusKit's inbound seam
refusing a peer's erase of a drawer the device holds as ever accepted
(LOCUSKIT_SPEC § S-3). The `remoteWins` arm, which writes no HLC, runs its
delete in one transaction too, so a storage wrapper that splits a delete per
matched row commits all of it or none, and returns the same error. A record
held in the schema-skew queue, tombstone or upsert, whose replay at `enable`
the storage refuses (`StorageError.constraintViolation` /
`StorageError::ConstraintViolation`) is dropped from the queue, because a
refusal gives the same answer on every enable and a held copy of refused
content must not stay on disk (LocusKit's inbound seam refuses a peer write to
an erased drawer this way). Any other failure stays queued for the next
enable. A storage wrapper therefore raises `constraintViolation` only for a
deterministic refusal, never for an order-dependent failure such as a parent
row that has not yet arrived. A storage's refusal of an operation on a table
that has no declaration on that instance is order-dependent in the same sense
(a later open or migration may register the declaration), so it too must be
reported as a case other than `constraintViolation`; B-12 states what
ConvergenceKit relies on there. The CloudKit fan-out of a legacy `CKRecord.ID` deletion counts a
refused delete as a conflict and moves on to the next table; each of its
deletes also runs in one transaction. The record is
dropped, not retried (the relay drains it; the CloudKit change token advances),
so the refusing device keeps the row and nothing re-sends it: the devices
disagree until the row is written again there (LOCUSKIT_SPEC § S-3).

Two refusal contracts sit under the engines today. The silent one returns 0
from `deleteSync` / `delete_sync`, and the engine records the tombstone HLC as
for an applied delete: the sensitivity ceiling's guard on a row held above the
ceiling (I-14) and GeniusLocusKit's `DerivationSyncStorage` keeping a retracted
row's artifacts. The throwing one is LocusKit's S-3 seam: it throws, nothing is
written and the record counts as a conflict. A new refusal at a storage seam
uses the throwing contract. The S-3 seam also refuses, whatever the HLC, any
peer insert or upsert to a drawer erased on this device (ledgered, or held as a
tombstoned row), so a re-delivered erase marker (an upsert) for such a drawer,
which passes the LWW gate when its HLC equals the stored one, counts as a
conflict and changes nothing; the engines skip it as they skip any refused
record and do not retry it. An erase that arrives as a tombstone delete of a
row already absent here is not refused and is not a conflict.
The durable local HLC storage location for both backends is the side table,
not the application row. This local side metadata is distinct
from CloudKit's `moot_sync_hlc` wire field. Note on `pushOnly` and tombstones: a
`pushOnly` table (I-5) silently swallows remote tombstones; it never
accepts inbound deletes. Consumers who need delete propagation on
`pushOnly`-declared tables must use soft-delete bitmap columns instead.
On tombstone apply, parked outbox entries for the affected `(table, rowKey)` are
also purged: they will never push (is_parked=1) and retaining them after the row
is deleted is indefinite payload storage. A `lastWriterWinsByHLC` delete applied
below a stored tombstone stamp purges only the entries strictly older than the
delete, on both engines, so a parked local write newer than the delete is kept.
Parked entries exist only in
CloudKit's `_ck_outbox`. The CloudKit engine purges them from its own declared
table. The Swift Federation engine purges them only after it has attached
CloudKit's side declaration on the storage instance, read-only; on an instance
where CloudKit's side schema is absent, or cannot be attached, it skips the
purge and the tombstone still applies. B-12 gives the attach rules. The Rust
Federation engine, whose `_fed_outbox` has no parked state, runs no purge.
Side-table tombstone HLC entries older than `SyncTombstone.gcRetentionSeconds`
are compacted by a daily `TombstoneGC.compact` sweep scheduled in the convergence
loop after each successful pull cycle. An expunge fence (B-19) is not a tombstone:
it carries no HLC, it applies no delete, and `TombstoneGC` never compacts it.

**B-10 (schema-skew pending queue):** A record whose
`schemaVersion` is strictly newer than the local receiver's is not rejected
as a conflict. Instead it is enqueued in the durable pending-skew side table
(`_ck_pending_skew` on CloudKit, `_fed_pending_skew` on Federation) for
deferred replay. Enqueue uses `upsertSync` (echo-suppressed origin) so the
held record is never re-entered into the outbox. The queue is capped at 512
entries; when the cap is exceeded, entries are evicted in `(received_at, id)`
order: the oldest `received_at` first, ties broken by ascending `id`. During `enable()`, after the side schema is ensured and the manifest
is loaded, the engine drains all queue entries whose `schema_version` matches
the current manifest version and replays them through `applyInbound` under the
normal conflict policy. Successfully replayed entries are deleted from the queue,
and so are entries whose applying write the storage refuses (B-9); any other
failure stays queued, a read failure during the apply included, whatever its
error case (B-12). A held
entry whose table the current manifest does not declare is skipped: no row
operation and no log line touch its table name, it stays queued, it is
counted in the held total below, and it leaves the queue only through cap
eviction. Entries held for schema versions not yet reached by the local estate remain in
the queue for the next `enable()` cycle. After replay, if the queue is still
non-empty, `SyncEvent.recordsHeldForMigration(count:)` is emitted so subscribers
can surface a "waiting for app update" indicator. Records whose
`schemaVersion` is strictly older than the local receiver's are rejected as
`schemaMismatch` and counted as a conflict (I-4).

A held entry's id is derived, never drawn. `PendingSkewQueue.entryID(for:)`
hashes the table name (UTF-8), a `0x00` separator, the 16-byte row key (RFC 4122
byte order) and the 16 HLC wire bytes (physical time as LE8, logical as LE4,
node as LE4) with FNV-1a-128. The 128-bit hash is written big-endian into 16
bytes, then bytes 6 and 8 (0-based) are set to the UUID version 8 pattern
(`byte6 & 0x0F | 0x80`, `byte8 & 0x3F | 0x80`). The Swift and Rust ports compute
the same id from the same record, and golden vectors pin it in both test suites.
Delivering the same record again upserts its entry, so the queue keeps one row
per record and that row's `received_at` becomes the later delivery's time.
`received_at` is the pull cycle's instant, formatted as ISO 8601 UTC to whole
seconds.

Implementation: `PendingSkewQueue.swift`, `SkewReplay.swift`.
On tombstone apply, pending-skew entries for the affected `(table, rowKey)` whose
stored record HLC is strictly older than the tombstone HLC are purged; entries
with a newer HLC survive: they postdate the delete and would win on replay.

*Dropping held entries by row key.* A caller can drop held records by
application table and row key, whatever their HLC. Swift:
`PendingSkewQueue.deleteEntries(tableName:rowKeys:in:sideTable:)`, which serves
`_ck_pending_skew` and `_fed_pending_skew` (the side table is a parameter;
`FederationSyncEngine.pendingSkewTable` names the Federation one). Rust:
`fed_pending_skew_delete_entries(txn, table_name, row_keys)`, which targets
`_fed_pending_skew`; the Rust port has no CloudKit queue. The queue holds one
entry per `(table, row key, HLC)`, so one key can drop several entries. A
receiver uses this to drop held schema-skew records of a source whose rows an
erasure removes. The rules every drop-by-key call shares are in B-11.

**B-11 (convergence loop):** The outbox drains on a
debounced cadence after local writes to prevent per-keystroke push storms.

*Outbound drain leg (implemented):*
`OutboxDrainDebouncer` is a pure actor scheduler that coalesces rapid
outbox writes into one push cycle. `arm()` is called after each
successful `OutboxStore.append` in `recordOutbound()`. If no further
arm() call arrives within the `coalescingWindow` (2 s: coalesces
batch upserts and interactive single-row edits into one push), the
trigger fires and calls `push()`. The `maxLatency` ceiling (10 s:
prevents indefinite deferral under a sustained write stream) bounds
trigger latency from the burst's first arm() regardless of ongoing write
activity. On `SyncError.transportFailure` the trigger re-arms with a
single-step backoff delay (`RetryPolicy.default.delay(forAttempt: 0)`,
~1 s ±20% jitter); the multi-step retry arc is owned by
`AdaptivePollScheduler`. `cancel()` is async and awaited by
`disable()` before clearing engine state (I-2 deterministic teardown).
Federation does not apply a symmetric debouncer: the Federation outbound
path uses the durable `_fed_outbox` SQLite side table (both
Swift and Rust legs, Federation side-schema v5) and a synchronous relay
transport. The debouncer's durable-append trigger is still deferred until
the hosted relay introduces meaningful async latency. Until then,
`push()` is host-triggered. Outbox entries survive `disable()`/`enable()`
cycles and process restarts; entries are confirmed-deleted only on
successful relay delivery, retaining on failure (retry-on-next-push).
After a Federation push with at least one paired peer completes normally,
both ports set the last-push stamp and emit one push-completed event carrying
the returned receipt, including when the batch is empty or no peer accepted
the send. An empty batch sends no envelope and confirms no outbox entries;
undecodable entries and entries whose outbound authorization throws stay
queued. Surviving entries are confirmed only when every actual peer send
succeeds; any relay send failure retains all survivors for retry. Fence purges
stand independently of confirmation and retry (B-19).
A failed confirm (the deletion of the delivered entries) fails the push in
both ports: Swift throws the storage error and Rust returns `TransportFailure`
(R-308, § 6), with no receipt, no last-push stamp and no push-completed event. The confirm
deletes the entries one by one, outside any transaction, so the entries deleted
before the failing deletion are gone; the failing entry and those after it stay
in the outbox for the next push. The peer already holds the envelope, and LWW
at the receiver absorbs the re-delivery.

*Dropping queued entries by row key:* an erasure that removes a source's rows
can drop that source's queued outbound payloads in the same transaction. The
fence (B-19) also covers delayed notifications and built batches, subject to
its per-handoff read boundary. Swift:
`OutboxStore.deleteEntries(tableName:rowKeys:in:)` on `_ck_outbox`, which drops
active and parked entries alike, and
`FedOutboxStore.deleteEntries(tableName:rowKeys:in:table:)` on the Federation
outbox (`FederationSyncEngine.outboxTable`, `"_fed_outbox"`). Rust:
`fed_outbox_delete_entries(txn, table_name, row_keys)`, which targets
`_fed_outbox`; the Rust port has no CloudKit outbox. The outbox holds at most
one entry per `(table, row key)` for each stored spelling of the key (append
coalesces, newest HLC wins), so the drop removes the queued payload for each
key. Every drop-by-key call, outbox and pending-skew queue (B-10) alike, follows
the same rules:

- It deletes every entry of the application table `tableName` whose row key is
  one of `rowKeys`, inside the caller's transaction, and returns the number of
  entries removed. A rollback of that transaction keeps the entries.
- Row keys are UUIDs because the stored spelling differs by port (Swift writes
  uppercase, Rust lowercase); an entry in either spelling matches.
- Duplicate keys are ignored. An empty list returns 0 and performs no storage
  operation.
- The deletes are sync-tagged, so they never echo outbound, and run in chunks.
  Each delete statement binds at most 900 row-key values (one per stored
  spelling of a key) plus the one table-name value, so at most 901 bound
  values.
- Every storage error propagates; none is swallowed.
- The call makes no declaration check of its own. Like the other public
  side-table stores (B-12), it requires the caller to have run the owning
  ensure on the same storage instance: `CKSideSchema.ensure(storage:)` for the
  `_ck_*` tables, the Federation engine's `enable` for the `_fed_*` tables, in
  both ports. Otherwise the storage's error for the missing table propagates.

A drop removes only the entries queued when it runs. It does not reach a change
committed before the drop whose observer notification is delivered after it, or
a batch a push has already built. An erasure therefore pairs the drop with the
expunge fence (B-19) in the same transaction. A push's fence filter (B-19)
removes entries without sending them to that peer. An entry removed before any
peer accepts it is not counted in `pushed`; an earlier acceptance still counts
(B-2).

*Inbound poll leg:* adaptive tiered polling is the correctness
path, fast cadence immediately after observed remote activity, backing
off to idle cadence when the zone has been quiet. Zone-subscription push
(`CKRecordZoneSubscription`) is an optional latency accelerator for host
apps holding APNs entitlements; a silent-push wakeup nudges the engine
to drain a pull cycle sooner than idle cadence would. All multi-device
behavior is sound under polling alone.

*Implementation note:* The poll leg is shipped.
`PollTierPolicy` (in `Sources/ConvergenceKit/Loop/`) is the pure
adaptive tier decision table: fast (20 s), mid (90 s), idle (5 min),
with a 2-minute activity window that holds fast tier after observed
activity to prevent premature decay. `AdaptivePollScheduler` (in
`Sources/ConvergenceKitCloudKit/Engine/`) is the owning actor that
drives the loop with injected sleep and pull closures, an interruptible
sleep sub-task for `nudge()`, and deterministic start/stop semantics.
`CloudKitSyncEngine.nudge()` is THE SEAM for external accelerators:
`OutboxDrainDebouncer` wires it after push; APNs silent-push
handlers call it via `handleRemoteNotification(userInfo:)`.
`enablePolling: Bool = false` (default) on `CloudKitSyncEngine.init`
prevents interference with existing tests that drive push/pull manually.

*Implementation note:* CKError backoff wired. Pull errors
are classified by `CKErrorClass`; retryable failures (throttle,
network) apply `RetryPolicy` exponential backoff with injected jitter
source. Effective sleep = `max(tier interval, backoffFloor)`. The scheduler
clamps the resulting floor to `PollTierPolicy.idleIntervalMs` (300 s): a
non-finite or over-cap floor becomes 300 s. A NaN `retryAfterSeconds`
suggestion is ignored before applying the policy. Success resets the attempt
counter; non-retryable errors (reclaim, conflict, permanent) leave tier
cadence unchanged.

*Implementation note:* The zone-subscription
accelerator is shipped. `ZoneSubscription.swift` extends
`CloudKitStateActor` with `registerZoneSubscription()` /
`deregisterZoneSubscription()`; `CloudKitSyncEngine+ZoneSubscription.swift`
surfaces them on `CloudKitSyncEngine`. Subscription ID is deterministically derived
("ck-zone-wake-<zoneIdentifier>") so registration is idempotent.
Routes through the `CloudKitDatabaseProtocol` seam: no direct
`CKDatabase` argument required. `RemoteWake.swift` extends
`CloudKitSyncEngine` with `handleRemoteNotification(userInfo:)`: parses
the dict-based CloudKit zone-change payload (`userInfo["ck"]["met"]["zid"]`),
verifies the zone matches this engine's manifest, emits
`SyncEvent.remoteWakeReceived`, and calls `nudge()`. The engine does
NOT touch UIApplication or NSApplication: APNs registration is the
host app's responsibility. Both files import only Foundation and
CloudKit so the kit builds unchanged for the resident launchd process
(which holds no APNs entitlements).

**B-12 (side-table governance):** All `_ck_*` side tables
(`_ck_sync_meta`, `_ck_outbox`, `_ck_change_token`, `_ck_sync_meta_cols`,
`_ck_pending_skew`, `_ck_device_identity` and `_ck_outbound_fence`) live under a
single `SchemaDeclaration` with `kitID "ConvergenceKit"` and a single version
counter (`CKSideSchema`, currently version 11). Each additional side table,
column or index increments the version; migrations are additive. No two
`SchemaDeclaration` entries share the same version number with different
table sets. Version ladder: `_ck_sync_meta`, `_ck_outbox`, and
`_ck_change_token` at v3 (v3 also adds `_ck_outbox.retry_count` and
`is_parked`); `_ck_sync_meta_cols` and `_ck_outbox.column_hlcs` at v6;
`_ck_pending_skew` at v7; the index `idx_ck_outbox_table_row` on
`_ck_outbox(table_name, row_key)` at v8; `_ck_device_identity` at v9 (it
previously held its own declaration in `DeviceIdentityStore.swift`; the v8→v9
create is idempotent for estates that already have the table; v4/v5 were never
used, so the version counter is monotonic but not contiguous); and full-width
HLC persistence at v10, which adds the `HLC.wireBytes` BLOB columns
`sync_hlc_wire` to `_ck_sync_meta`, `hlc_wire` to `_ck_outbox` and
`col_hlc_wire` to `_ck_sync_meta_cols`. The v9→v10 schema change adds these
columns and nothing else. The v10→v11 change adds `_ck_outbound_fence`, an
empty table keyed by `(table_name, row_key)` (B-19), and nothing else.
`CKSideSchema.ensure(storage:)` is schema-only: it never fills a NULL
`sync_hlc_wire`, and nothing else does. A row written before v10 keeps a NULL
wire, which reads as no HLC. None of the three carriers is backfilled. The legacy
packed columns stay in place; nothing reads `sync_hlc`, and runtime readers
never fall back to it. All seven tables
are consolidated under the one declaration.

The Federation backend keeps its own side schema: one `SchemaDeclaration`
with `kitID "ConvergenceKitFederation"`, currently version 8, under the same
additive rules. Its tables are `_fed_sync_meta`, `_fed_sync_meta_cols` (v2),
`_fed_pending_skew` (v3), `_fed_identity` (v4), `_fed_outbox` (v5) and
`_fed_peers` (v6); v7 adds the full-width `HLC.wireBytes` columns
`sync_hlc_wire` to `_fed_sync_meta`, `col_hlc_wire` to `_fed_sync_meta_cols`
and `hlc_wire` to `_fed_outbox`. No backfill runs for v7; an absent wire value
is read as "not yet observed", so the next incoming edit for that row or column
wins and repopulates it. v8 adds `_fed_outbound_fence`, the Federation twin of
the CloudKit fence table (B-19), with the same columns and primary key. Each
side declaration holds its own fence table; neither reads the other's.

*Opening contract.* Each engine must ensure its side-table declaration on the
storage instance it is given before its first side-table read or write on that
instance: `CKSideSchema.ensure(storage:)` for CloudKit, the Federation side
schema above for Federation, in both ports. Ensuring stays schema-only; it reads
and repairs no rows, and it runs no hop (ADR 0203, ADR 0210): it opens the
declaration through `open(schema:)`, so at the declared version it attaches, on
a store new to the declaration it creates it at that version
(PERSISTENCEKIT_SPEC I-7), and at any other stored version it is refused:
an older recorded schema or storage layout as `schemaUpgradeRequired`, a newer
one as `schemaNewerThanBuild` (§ 6, *A store at the wrong schema*), so `enable`
fails as it does for any ensure failure and the file is left unchanged.

*The upgrade (ADR 0203, ADR 0204, ADR 0210).* The side schemas' hops run only
inside `mootx01 upgrade`, through ConvergenceKit's schema-migrations target
(Swift `ConvergenceKitSchemaMigrations`, Rust crate
`convergence-kit-schema-migrations` at `ConvergenceKit/rust/schema-migrations/`),
which only `mootx01 upgrade` and the kits' public upgrade routines link; no
ConvergenceKit library target depends on it. Its one public routine,
`upgradeConvergenceKitSchema(storage:admission:)` /
`upgrade_convergence_kit_schema(storage, admission)`, takes PersistenceKit's
`SchemaUpgradeAdmission` (PERSISTENCEKIT_SPEC I-7):
- The admission comes first, before any storage call. Without it the routine
  throws `SchemaUpgradeNotAdmitted` and changes nothing.
- It brings each side declaration that has a ledger row below its declared
  version to that version: CloudKit's (`ConvergenceKit`, to 11; Swift, as the
  Rust port has no CloudKit backend), then the Federation's
  (`ConvergenceKitFederation`, to 8; both ports). A declaration with no row is
  left alone (its next `enable` creates it); a row at the declared version runs no
  hop and reads only the ledger. The hops are schema-only: none fills a row
  (B-12).
- It returns the stored and reached version of each declaration.

GeniusLocusKit's public upgrade routine calls it for a composed estate's store
with the admission it was given. Status: on develop `ensure` runs `migrate(to:)`,
which applies the ladder; the ConvergenceKit firewall order makes `ensure` refuse
and moves the hops into the routine. The public side-table stores (`OutboxStore`, its
`deleteEntries` included, `FedOutboxStore.deleteEntries`, `PendingSkewQueue`,
its `deleteEntries` included, `SkewReplay`, `ColumnHLCStore`, `TombstoneGC`,
and `DeviceIdentityStore`'s `load`, `save` and `loadOrMint`), the expunge fence
write `OutboundFenceStore.fenceEntries` (B-19), and the Rust functions
`fed_outbox_delete_entries`, `fed_pending_skew_delete_entries` and
`fed_outbound_fence_entries`, do not ensure for themselves: the caller must have run the ensure for the
declaration that owns the target table on the same storage instance. A failed Federation `enable`, in
either port, leaves the engine with no storage handle, so nothing it does
afterwards, pairing included, persists a row to an instance whose side
declaration may never have been registered; pairing on such an engine stays in
memory. The Rust engine takes its storage handle only once every fallible step
of `enable` has succeeded; its `enable` holds the engine exclusively, so nothing
else runs on it meanwhile. The Swift engine takes the handle once its side
declaration is ensured and its persisted identity is loaded, and clears it again
if a later step of `enable` fails. A pairing that reaches the Swift engine while
a later step is suspended is therefore signed with the estate identity and
persisted to `_fed_peers`.

*The Federation purge of CloudKit's parked entries.* On a tombstone apply the
Swift Federation engine purges parked outbox entries (B-9) (below a stored
tombstone stamp, only those strictly older than the delete) from CloudKit's
`_ck_outbox`, a table the Federation side declaration does not declare. It meets
the opening contract by attaching CloudKit's side declaration on the instance
with `openExisting(schema:)` first, which runs no DDL and writes no ledger row.
After the tombstone's transaction commits, while it has not attached on this
`enable`, the engine reads CloudKit's ledger version with
`currentSchemaVersion(for: "ConvergenceKit")`, a read that never touches a
`_ck_*` table:

- **0**: CloudKit's side schema is absent on this instance. The purge is skipped
  and no `_ck_*` table is touched. Absence is not remembered: the next tombstone
  reads the version again, because a CloudKit engine on the same instance may
  create the side schema later.
- **Equal to `CKSideSchema`'s version**: the engine attaches the declaration,
  once per `enable`, then runs the purge.
- **Any other version**, or `openExisting` failing with
  `StorageError.constraintViolation` or `StorageError.featureGated`: the
  instance cannot attach. The purge is skipped for the rest of that `enable`,
  and the engine logs this once, with no values.

Every other error, from the version read, the attach or the purge's read of
`_ck_outbox`, propagates as `SyncError.transportFailure`: the pull counts one
conflict, and schema-skew replay keeps the held record queued. The tombstone's
own transaction has committed by then. The attach state belongs to one `enable`:
it starts unattached at the start of every `enable`, before schema-skew replay
applies held records, and again at `disable`. If a CloudKit engine brings a
stale ledger to the current version meanwhile, the Federation engine purges
again only from its next `enable`. Tombstones that reach the purge while an
attach is running wait for that attach and do not attach again. A tombstone
applied by a pull that outlived its `enable` (the engine was disabled, and
perhaps enabled again on another instance, while the pull ran) decides
against its own instance alone: it reads the version and attaches there, and
neither reads nor sets the attach state of a later `enable`.

The "cannot attach" reading rests on how the backends use these two cases today:
the SQLite, PostgreSQL and InMemory backends throw `constraintViolation` from
`openExisting` only for a permanent schema refusal (a ledger at another version,
a declared table or column that is missing, or a table another kit has declared
with a different layout), and `featureGated` only from a storage that has no
read-only open. The `Storage` protocol does not promise this; a storage that
used either case for a transient failure would turn the purge off until the
next `enable`. The Rust Federation engine has no parked purge.

*Decision reads are never defaulted.* A storage read whose result decides what an
apply or an `enable` does propagates its error, a refusal included; it is never
read as a default value (no row, no HLC, zero, an empty queue), in either port.
During inbound apply:

- The `localWins` arm's existence count (B-4). The record is not applied; on pull
  the existing refusal path logs one `apply refused` line (B-18) and counts one
  conflict in the receipt.
- The side-table reads that gate an apply: the row HLC, the tombstone HLC and the
  column HLCs. Their error fails the apply.
- A record naming a table the manifest does not declare. On pull it is refused
  before any row operation, as `unsupportedTable` (§ 6) with the `unknown table`
  log reason (B-18). In schema-skew replay at `enable` it is skipped: no row
  operation and no log line touch the name, and the record stays queued (B-10).

At `enable`, a Federation engine fails, in both ports, when the schema-skew queue,
the count of records still held or the `_fed_peers` table cannot be read: running
on with no peers would stop sync silently, and the held records stay queued.

The expunge fence read (B-19) is a decision read as well. At enqueue it is part
of the append's transaction and its error fails the append; at push it fails the
push with `transportFailure`. A fenced key is never read as unfenced.

The rule does not reach three kinds of read, which keep their current handling:

- Decoding a stored value. A storage error from the read still propagates, but a
  stored HLC that is absent or does not decode is read as "not yet observed", as
  the v7 note above describes.
- Informational reads. At Federation `enable`, both ports count the durable
  outbox entries left by a prior process only to log them; a failed count logs
  nothing and `enable` goes on.
- A batch preload with a propagating fallback. The CloudKit pull first reads the
  row HLCs of a whole batch in one query; if that query fails, each record falls
  back to the per-row read, which propagates its error. A row that appears again
  later in the batch reads per row, never from the preload.

*Replay classification.* During schema-skew replay at `enable`, a held record is
dropped only when the storage refuses the write that applies it with a
constraint refusal (B-9). A failed read during the apply keeps the record queued,
whatever its error case. Both ports meet this and agree: a read error during
apply keeps a held record queued. Every read an apply makes before its applying
write (the `localWins` existence count, the `appendOnly` existence check, the
row, tombstone and column HLC reads) reports its error as a transport failure
(`SyncError.transportFailure` in Swift, `SyncError::TransportFailure` in Rust),
never as a storage refusal, so only the applying write can be classified as
one. A pull counts either kind of failure as one conflict, except for CloudKit's
required older-than outbox purge below, whose failure fails the pull. ConvergenceKit
still relies on a storage reporting its refusal of an operation on an undeclared
table as a case other than `constraintViolation` (B-9): if it used that case for
the applying write, both ports would drop the held record.

*Atomic older-than outbox purge (CloudKit).* A winning `remoteWins` or
`lastWriterWinsByHLC` upsert, and a winning `remoteWins`, `lastWriterWinsByHLC` or
`fieldLevelLWW` tombstone, must purge the row's outbox entries strictly older than
the inbound HLC inside the same serializable transaction as the applying write
and its required HLC metadata writes (R-310). This includes an `appendOnly` table
with `allowsTombstones`, whose tombstones use the LWW path. Any query or delete
error in this purge rolls back that record's apply, its metadata writes and every
older-than deletion in that transaction, including deletions that succeeded
before a later deletion failed. The pull throws `SyncError.transportFailure`
before assigning or saving the change token, so the winning record is offered
again on the next pull; it is not counted as a per-record conflict. During
schema-skew replay, any failure of this purge keeps the held record queued.
A purge's constraint refusal is not an applying-write refusal and never drops
the held record. Other apply failures retain their classification above.

`OutboxStore.deleteMatchingOlderThan` propagates every query or delete error
unchanged and returns the sum of actual deleted-row counts. It opens no
transaction of its own; CloudKit uses the apply transaction's row store. A direct
storage-based call can therefore leave earlier deletions committed if a later
statement fails. Parked-only and skew cleanup remain outside the mandatory
apply-and-purge transaction and stay best-effort as listed below.

*Best-effort side-table writes.* Not every side-table write propagates its error.
In the cases below a failure is discarded silently in both Swift and Rust, and
the operation that triggered the write goes on:

- After a tombstone apply: the purge of held skew records for the row older than
  the tombstone, in every engine; and on CloudKit, the purge of parked outbox
  entries for the row. The Swift Federation purge of CloudKit's parked entries
  is not on this list: its version read, attach and query propagate their errors,
  as described above; only the deletion of each matched entry is discarded on
  failure, as in CloudKit's parked purge.
- The column-HLC clear inside a `fieldLevelLWW` tombstone transaction. Where its
  failure ends the transaction, the apply fails instead.
- The deletion of settled entries after skew replay; an entry left behind
  replays again, idempotently. In Rust, the skew queue's cap eviction (Swift
  propagates its reads).
- On CloudKit, the change-token save and clear in a pull, and the park and
  retry-count updates in a push.
- Tombstone compaction (B-9). A pull never fails because of GC. In every engine
  an unreadable GC sentinel skips that sweep rather than compacting, and the
  next pull tries again.

**B-13 (slot registry claim/heartbeat/fence contract):**
The CloudKit device slot registry enforces the following behavioral
contract for every device that participates in a multi-device estate:

1. **Claim.** On `enable()`, the engine claims one of the 15 assignable
   CloudKit HLC node-ID slots via `SlotClaimOperation` using CloudKit CAS
   (`ifServerRecordUnchanged`). The claim is atomic: exactly one device wins
   each slot per epoch. On CAS race loss the engine retries with jittered
   exponential backoff. After `maxAttempts` all fail, `slotExhausted`
   is thrown.

2. **Preferred-slot stability.** The previously claimed slot is passed as
   `preferredSlot` on subsequent enrollments to reduce unnecessary re-mints
   and HLC namespace changes.

3. **Heartbeat.** At the start of every push cycle (BEFORE reading the
   outbox batch) `EpochFence.heartbeat` fetches this device's own slot
   record from CloudKit and writes the current HLC into `last_active_hlc`
   via a conditional CAS save. The heartbeat doubles as an epoch fence (see
   below). Slots that have never heartbeated (ghost slots, `lastActiveHLC ==
   HLC.zero`) that are older than `SlotGhostWindow` (1 hour) are eligible
   for fast-path eviction.

4. **Epoch fence.** The `EpochFence.heartbeat` CAS compares the registry
   record's epoch to the locally-stored identity epoch. A mismatch means the
   slot was evicted and re-epoch'd while this device was inactive. The engine
   throws `reenrollRequired` BEFORE reading or applying any outbox entries.
   The fence is a push-cycle step: `push()` first runs `pull()` (so inbound
   records from that pull may already be applied), then runs the fence, then
   reads the outbox batch. The push cycle catches `reenrollRequired`,
   re-enrolls (item 5) and continues the push with the re-minted entries.
   Applying records under a superseded node-ID would produce HLC ties whose
   LWW resolution differs across replicas (silent divergence).

5. **Re-enrollment.** On the fence's `reenrollRequired`, or on enable-time
   identity supersession, the engine: (a) obtains an authoritative slot claim
   via `SlotClaimOperation`; (b) re-mints the eligible surviving pending
   outbox entries under the new node-ID via `OutboxStore.remintAll`, excluding
   every key an expunge fence names (B-19); (c) persists the new identity.
   A queued entry may already have been delivered before a confirmation
   failure, so re-minting does not recall that delivery and does not guarantee
   an HLC newer than every confirmed one. It mints row HLCs from the supplied
   node ID and time without loading confirmed HLCs; captured column HLCs are
   preserved rather than re-minted.

   **Enable-time detection.** `enable()` compares the stored identity with the
   `(slot, epoch)` its claim returns. A different slot, or the same slot at a
   higher epoch, is a supersession. That claim supplies step (a); the engine
   then runs (b) and (c), and updates the HLC generator before starting
   observers, the drain debouncer or data push/pull. Zone setup and registry
   I/O already occur during `enable()`, but no data push or pull runs under
   the superseded node-ID. Detection includes epoch changes even when the
   numeric slot is unchanged. A claim that returns the stored slot and epoch
   unchanged re-mints nothing; the confirmed identity is still saved and the
   HLC generator updated. A claim failure propagates its existing error and
   does not complete enable. A failed claim or remint leaves the previous
   identity persisted, so a retry can detect supersession from its next claim.

6. **Eviction.** When all 15 slots are occupied, `SlotClaimOperation` runs
   `SlotTable.claimSlot` to pick an eviction candidate. Ghost slots (never
   heartbeated, claimedAt older than `SlotGhostWindow`) are preferred (the
   fast path). Otherwise the slot with the oldest `lastActiveHLC.physicalTime`
   beyond `SlotLongInactivityWindow` (30 days) is chosen. Eviction bumps the
   epoch atomically via a CAS save; a race loss retries. When no candidate
   qualifies, `slotExhausted(activeCount:)` is thrown.

**B-14 (column projection):** `SyncedTable` carries an
`excludedColumns: Set<String>` field (Swift) / `excluded_columns: HashSet<String>`
(Rust). Exclusion semantics only (not inclusion). JSON key `"excludedColumns"`;
omitted when empty for backward compatibility. Two enforcement points per backend:

1. **Outbound (before outbox enqueue):** the outbox entry strips all excluded
   columns from the record's values before append. Two storm-kill evaluation paths:

   - **Precision kill** (when `TableChange.changedColumns` is present): if
     `changedColumns.allSatisfy({ excludedColumns.contains($0) })`, the write is
     suppressed even when non-changed sync columns survive the projection strip
     (e.g., a derived-column recompute that reads and re-saves sync columns in the
     merged row). This closes the mixed-column false-enqueue gap.
   - **Classic kill** (fallback when `changedColumns` is nil): if, after stripping,
     the only remaining value is the primary key (`Projection.isStormKill`), the
     update is not enqueued.

   Delete events (tombstones) are never suppressed regardless of `excludedColumns`.

2. **Inbound (before conflict-policy switch in `applyInbound`):** excluded columns
   are dropped from the inbound record before the policy switch. A peer on a
   different manifest version may send columns this manifest marks excluded;
   dropping them prevents overwriting locally-computed derived values with stale
   remote copies. The drop is logged at warning level with the column list.

`Projection.outboundStrip`, `Projection.isAllExcluded`, and `Projection.isStormKill`
(Swift) / `outbound_strip_change` (Rust) are the canonical implementations.
The `with_excluded_columns` builder on `SyncedTable` (both legs) is the ergonomic
construction path (see CONVERGENCEKIT_INTERFACE.md §SyncedTable).

**Note: CloudKit exclusivity:** The CloudKit backend is
Swift-vertical only, following the same precedent as Metal compute kernels.
CloudKit has no Rust API, and the no-FFI constraint between Swift and Rust
legs is immutable. Vocabulary and wire-format changes (including additions
from B-8) still carry byte-identical Rust twins per C-8. The Rust
vertical's multi-machine story is Federation
(the engineering disclosure model in `SYSTEM_ENGINEERING_REFERENCE.md` § 7.2).

**B-16 (source-aware export and retraction):** the storage-owning process composes
`DerivationSyncStorage` outside `SensitivityFilteredStorage` (in Rust, outside
`locus_kit::sensitivity_filtered_storage::SensitivityFilteredStorage`), passes that storage
to the engine, and installs the same domain authorizer as
`SyncManifest.outboundAuthorizer`. Current source correlation and authorization
are checked at observation and again before encoding cached outbox payloads.
Normal/Elevated eligibility applies to metadata as well as content;
Restricted/Secret or unresolved source correlation cannot authorize export.
A previously exported row that loses eligibility is retracted with a body-free
tombstone. Receiving a retraction removes exported content; self-delivery does
not delete the sender's authoritative restricted copy. An erasure that removes a
source's rows can drop that source's queued outbound payloads in the same
transaction (B-11), and a receiver can drop that source's held schema-skew
records (B-10). The same erasure also fences the erased keys (B-19) in that
transaction, beside the drop, in every backend whose side declaration the
composition has initialised, whether or not the backend is enabled. The
composition determines that from the recorded schema version of the declaration,
never by probing for a table, and it never initialises a backend only to fence it.

`SyncedTable.allowsTombstones` defaults to false (Rust `allows_tombstones`,
`with_tombstones()`). The derived manifest opts in for facts, results, parts,
bindings and canonical rows, allowing privacy retraction of otherwise append-only
artifacts through the tombstone HLC gate. Diary retains its default append-only
delete behavior. CloudKit encryption is explicitly declared for source content,
fact text/evidence/projection, result envelopes, part payloads, canonical values,
and provider/claim payloads; encryption does not replace export authorization.

**B-17 (derived identity and durable local clocks):** the production derived
manifest uses kit ID `MootEstateDerivedV1` and the GLK composite schema version,
including the 1.13→1.14 elevator. Domain tables, marker/backfill and manifest
advance together; a Locus-only version cannot advertise this composite contract.
Existing kit/schema gates continue to reject incompatible downgrade traffic.
`tableScopedRecordIDs` defaults to false; the derived CloudKit manifest opts in
to record names `"<kitID>_<table>/<UUID>"`. Related fact, binding and canonical
rows may share a UUID without overwriting each other's CloudKit records. Decoding
validates the table/kit prefix and the existing row-key derivation, preserving
the payload primary key's type and exact text spelling. Legacy UUID-only record
names remain readable. Scoped external deletes resolve only the named table;
tombstone lookup handles the existing UUID/text key representations. A body-free
tombstone for a non-UUID TEXT key deletes nothing; this is an open defect. The
`appendOnly` and `localWins` reads also match a payload's non-UUID text primary
key, subject to the PostgreSQL qualification in B-4.

At outbound observation, the local row clock, optional column clocks and durable
outbox entry commit together before push. A delayed older inbound row therefore
cannot overwrite a newer local edit while its outbound entry is still queued.
This contract applies to Swift CloudKit and Swift/Rust Federation; Federation
already carries table identity separately. It does not make a transport batch or
multiple application-table publications distributed transactions.

**B-18 (receiver recovery and composition):** `postApplyIntegrityHook` receives
`AppliedBatch` after a nonempty applied batch in both ports. Failure adds a
conflict without rolling back applied rows; ordinary hook writes remain local
writes and can sync. GLK uses bounded, idempotent reconciliation with local-only
acceptance state, avoiding outbox echo. Source, fact, binding, result and parts may
arrive in any order. Incomplete delivery waits: GLK's acceptance cursor laps the
received results, so a waiting result, including a fact result whose cited
qualification receipt is not accepted yet, is checked again once per lap with no
expiry (GENIUSLOCUSKIT_SPEC § Transferred derivations). Malformed, stale or
unauthorized data cannot advance acceptance; a received row the receiver cannot
read as a valid derivation (a corrupt acceptance pointer included) is counted
invalid and the pass moves past it, in both ports.

Drawer operational bits 27, 28 and 29 (span indexed, facts extracted, facts
rejected) and kg-fact bit 14 describe work the receiving device did, so the
receiving device recomputes them instead of taking the peer's. ConvergenceKit
itself applies rows as received; the rule lives in LocusKit's inbound seam, the
storage every consumer composition hands the engine (`InboundSyncStorage` in both
ports, under `SensitivityFilteredStorage` in both;
LOCUSKIT_SPEC § INBOUND_DEVICE_LOCAL_BITS). It runs before the sync-tagged write,
so the recompute never re-enters the outbox, and it refuses an `operationalBitmap`
it cannot read.

**Refused inbound records are logged.** Every engine
that counts an inbound record as a conflict and moves past it writes one log line
for that record, naming its table and its row key and a fixed reason, never a
column value and never the underlying error's text (a refusal's detail can carry
what the peer sent). The reasons: `kit mismatch`, `older schema`, `unknown table`,
`schema-skew hold failed`, `apply refused` (the storage or a consumer guard refused
the write), and, CloudKit only, `undecodable` (table and key are then the
placeholder `<undecoded>`). Only strings this device vouches for reach the line:
the table is named only when this device's manifest declares it, any other name
(it arrived from the peer) is written as `<unknown len=N>`, N its length in
Unicode scalars in both ports, and the key is the
parsed row UUID in lower case. So a peer cannot put a newline or forged text into
the log. Swift writes it through `InboundRefusalLog.write(table:key:reason:to:)`
(with `InboundRefusalLog.tableLabel(_:declared:)`) to the engine's OSLog logger at
error level, public: the CloudKit pull cycle and the federation engine. Rust has no
logging dependency and writes the same line to stderr in the `[federation]` style:
`[federation] refused inbound record: table=<t> key=<k> (<reason>)`. Envelope-level
refusals (unknown sender, signature, key mismatch, undecodable batch) keep their
existing lines; they name no record.

A protocol-marked fact is invisible until its
marker and binding match an accepted result; truly unbound legacy/manual facts
retain their existing behavior.

Receiver policy comes from the explicitly configured local trusted profile
catalog and receiver contracts, without loading weights or trusting remotely
advertised ranks. Baseline rank zero requires explicit local permission.
`DerivationSyncSession` installs the hook and exposes independent recovery;
product startup and ambient recovery also retry after empty pulls, restart or a
failed hook. The macOS resident daemon owns storage and engine operation through
`DaemonSyncComposition`; the app reaches it through the authenticated HTTP
adapter. The iOS sync owner composes the same domain storage/receiver contract.
`SyncReceipt` counts transport outcomes; `DerivationReceiverReport` reports domain
acceptance and waiting/refusal outcomes separately.

**B-19 (outbound expunge fence):** an expunge fence is a durable record that a
row key of an application table must not leave this device through the outbox.
The erasure that removes the row writes it (B-16). It has two effects: an append
whose transactional check sees the fence appends nothing, and a push whose
handoff check sees the committed fence excludes the key from that handoff.

*Tables.* Each backend owns one fence table in its own side declaration, and
neither reads the other's: CloudKit `_ck_outbound_fence` in `CKSideSchema`
(`CKSideSchema.outboundFenceTable`), and Federation `_fed_outbound_fence` in the
Federation side declaration (`FederationSyncEngine.outboundFenceTable`). Each has
the columns `table_name` (TEXT) and `row_key` (TEXT, the canonical lowercase
UUID), with primary key `(table_name, row_key)`. The tables are additive and
start empty: a populated estate needs no repair, and no fence is inferred from
history. Fence rows are kept indefinitely. Nothing removes them: not
`TombstoneGC` (B-9), not `disable` and `enable`, and not a restart.

*Write.* Swift: `OutboundFenceStore.fenceEntries(tableName:rowKeys:in:sideTable:)`,
`@discardableResult`, `async throws -> Int`. Rust:
`fed_outbound_fence_entries(txn, table_name, row_keys)`, which targets
`_fed_outbound_fence` and returns `StorageResult<usize>`. The write:

- runs inside the caller's transaction, in the shape of the drops by row key
  (B-11);
- treats a key in either stored spelling as the same key, and stores it in
  canonical lowercase. The count it returns is the number of logical keys newly
  fenced, so a key that is already fenced counts 0;
- performs no storage operation for an empty list and returns 0;
- writes sync-tagged rows and propagates every storage error;
- binds at most 900 values per statement, the table name included, so at most
  899 key spellings per statement. The drops by row key keep their own bound of
  900 keys plus the table name (B-11);
- makes no declaration check, and never ensures, probes or drops a table. The
  caller must have run the owning ensure on the same storage instance (B-12).

*Enqueue.* Every outbound enqueue path reads the fence in the same transaction
as its append, before it writes the row or column metadata, so a fenced key is
neither appended nor restamped. The paths are each engine's storage observer;
the public storage-based overloads `OutboxStore.append` and `FedOutboxStore.append`;
Rust `FederationSyncEngine::enqueue`; and CloudKit's re-mint of pending entries
under a new node ID (I-11). The check covers an ordinary local update of a fenced
key, so a scrub of an erased row does not enqueue. The `appendOnly` rule (B-4) is
unchanged. A fence read error is reported by the caller's path: an observer logs
it through the boundary it already uses and appends nothing, which is the fail
closed reading (B-12); a direct caller receives the error and owns its append
transaction's commit or rollback. An observer whose HLC generator refuses to
mint a stamp for a change that carries no HLC (the last stamp has no
representable successor, R-295) logs one line naming the table and withholds the
change: nothing is queued, no side-table write happens, and the change is not
retracted. A change that carries its own HLC is unaffected. This holds in both
ports. An observer failure cannot roll back the source write, because observers
run after that transaction has committed.

*Push.* A push reads the fence for every entry it is about to send, after
authorization and as the last step before the transport, once for each paired
peer's handoff. That includes the tombstones the authorizer's denial turns an
update into. Entries of fenced keys are removed from the batch and their outbox
rows are deleted. A Federation push re-encodes and re-signs the surviving payload
for each peer, so no peer receives a payload signed over the pre-filter batch.
The receipt counts each record once when at least one peer accepts it (B-2), so
a record removed before a peer's handoff is not accepted by that peer. A failed
send retains the surviving entries for retry. When every send succeeds, the
surviving entries are confirmed. The removal of fenced entries stands whatever
the send outcome. If the fence empties a paired Federation batch before its
first handoff, it completes as an empty paired push (B-11), with no envelope
sent. If emptied between handoffs, it sends no further envelope and still counts
earlier acceptances. A fence read error fails the push with `transportFailure`
(B-12), without confirming survivors; earlier purges and handoffs still stand.
The fence filter is a separate reason to withhold. It is not an authorizer verdict
and reports no authorizer error. The outbound authorizer stays installed as
defence in depth.

*Boundary.* The fence limits what a send can contain. It does not reach what a
receiver already holds. A send whose fence read sees the committed fence carries
no fenced key. A send whose read ran before the expunge committed counts as sent
before the erasure, and a batch already handed to the transport is not recalled.
The erasure is an ordinary replicating application row, committed in the
expunge's transaction. Its outbox entry is captured by the observer after that
commit. No outbox write happens inside the source transaction, and no order
between the erasure and an earlier send is claimed (Playground Rule 7). Receiver
correctness in either arrival order belongs to the consuming composition. A row
re-added under a new key is not fenced and syncs.

*Scope.* This requirement changes no receiver-side behaviour, no wire format, no
`appendOnly` behaviour and no schema-skew rule (B-10). Conformance is C-18.

## § 6: Error model (conceptual)

Errors are the `SyncError` enum (shape in INTERFACE § 4). Categories:

| Category | Trigger | Recovery posture |
|---|---|---|
| `notEnabled` | `push`/`pull`/`subscribe` before `enable` | abort; caller must enable first |
| `alreadyEnabled` | second `enable` without `disable` | abort; caller must disable first |
| `schemaMismatch(expected,received)` | inbound record's schema version is strictly OLDER than receiver's (downgrade apply) | reject record; counted as conflict (B-10; future-schema records are held, not rejected) |
| `kitMismatch(expected,received)` | inbound record's kit ID ≠ receiver's | reject record; cross-kit safety guard |
| `transportFailure(detail)` | CloudKit `modifyRecords` / `recordZoneChanges` failure | surface; retry the cycle |
| `decodingFailure(detail)` | malformed wire bytes / missing metadata field; a Rust timestamp whose seconds value is outside -2^53 to 2^53, refused by `TryFrom<SyncValueBox>` or `SyncValueMap::into_typed` (B-5) | reject record; counted as conflict on inbound apply; a direct caller of the Rust conversion receives the error |
| `encodingFailure(detail)` | record encode or signature failure on push | abort the push cycle |
| `peerUnreachable(identity)` | Federation peer not reachable | surface; retry |
| `authenticationFailed(detail)` | Federation identity/auth failure | surface; do not apply |
| `unsupportedTable(name)` | inbound record names a table absent from the manifest | reject record |
| `corruptRemoteIdentity(recordName)` | CloudKit-only: CKRecord identity is neither a valid legacy UUID nor a valid declared table-scoped identity | quarantine record; counted as conflict; pull continues |
| `reenrollRequired(slot:staleEpoch:currentEpoch:)` | CloudKit-only: device's `(slot, epoch)` has been superseded by eviction and re-epoch; raised by the push cycle's epoch-fence heartbeat, after the push cycle's leading pull and before any outbox entry is read | engine re-claims a fresh slot, re-mints pending outbox entries with the new identity, then resumes; does not abort the push cycle |
| `slotExhausted(activeCount:)` | CloudKit-only: all 15 assignable slots are occupied by recently-active devices | surfaced to caller; loud; no records applied until a slot is freed |
| `hlcCounterExhausted` | the HLC generator refused a stamp because its last stamp has no representable successor (R-295); Swift `OutboxStore.remintAll`, the CloudKit push heartbeat and the Federation push throw it; the Rust Federation push returns `HlcCounterExhausted` | none at this layer, the clock's stamp space is exhausted; surfaced to the caller; no stamp is invented |
| `schemaUpgradeRequired(detail)` | a side-schema ensure or attach meets a store whose recorded schema or storage layout is older than this build declares: PersistenceKit's `frozenSchemaRequiresMigration` or `storageLayoutRequiresMigration` | abort; run `mootx01 upgrade`; nothing is written |
| `schemaNewerThanBuild(detail)` | the same ensure or attach meets a store whose recorded version is newer than this build declares: PersistenceKit's `schemaMismatch` | abort; the store needs a newer build; nothing is written |

Per-cycle inbound rejections (`schemaMismatch`, `kitMismatch`,
`decodingFailure`, `unsupportedTable`, `corruptRemoteIdentity`, signature
failure) are caught, logged, and counted in the receipt's `conflicts`;
they do not abort the whole cycle. `notEnabled`, `alreadyEnabled`,
`transportFailure`, `encodingFailure`, `hlcCounterExhausted`,
`schemaUpgradeRequired` and `schemaNewerThanBuild` are thrown to the caller.

**A store at the wrong schema (ADR 0299).** Every side-schema ensure and attach
classifies PersistenceKit's version refusals the same way in both ports: an
older recorded schema or storage layout is `schemaUpgradeRequired`, a newer one
is `schemaNewerThanBuild`, and each `detail` is `<step>: <the storage error's
text>`, with `<step>` naming the ensure or attach (for example `ensure
_fed_sync_meta`). The Federation start, the CloudKit enable and the Federation
attach of the CloudKit side schema use it, and so does Rust
`load_or_mint_identity`, which returns `SyncError`. Any other storage error
from those steps keeps the rule below. Status: built in ConvergenceKit's zone
and not yet on develop, where these refusals reach the caller as the storage
error (Swift) or as text (Rust `load_or_mint_identity` returns `String`).
`corruptRemoteIdentity`, `reenrollRequired`, and `slotExhausted` are
CloudKit-only; they are never thrown by the Federation or None backends.

**An HLC refusal (R-295).** Both ports return the error (Swift
`hlcCounterExhausted`, Rust `HlcCounterExhausted`). A refused mint is reported,
never trapped, and no stamp is invented. Swift `OutboxStore.remintAll` stops at
the refusal: entries already re-minted stay re-minted, later ones are untouched,
and the caller does not persist the new identity, so the next `enable` detects
the supersession again. The CloudKit push heartbeat aborts the push before the
epoch fence and before the outbox batch is read, so the refusal itself writes
nothing to the outbox. The Federation push of both ports mints the batch
envelope's HLC through the engine's own HLC generator, so the envelope carries
the engine's node ID, and refuses before any expunge-fence purge or send, with
every entry retained. Observers never throw: they log and withhold the change
(B-19, *Enqueue*).

**A storage error this document does not classify (R-308).** It reaches the
caller of a Federation engine entry in each port's own idiom: Swift rethrows
it unchanged, and Rust returns it as `SyncError::TransportFailure`, with a
detail that names the operation and the step and carries the error's text.
Rust's engine methods return `SyncResult`, closed over `SyncError`, which has
no storage case, so every such fault rides in `TransportFailure`; Swift's
engine entries use untyped `throws`, so the same fault arrives as the
storage's own error. The outcome is the same in both ports: the call fails
with the side effects the contracts state (B-7, B-11 and the rest). Where
this document names an error case for a failure, that case governs both
ports and this rule does not apply (B-12's replay classification is one:
every read an apply makes reports `transportFailure` in both ports).

### Per-record push error taxonomy (CloudKit-only)

When `modifyRecords(atomically: false)` returns, each record carries its
own `Result<CKRecord, Error>`. The engine classifies each per-record error
into one of four postures and acts immediately:

| Posture | Trigger | Outbox action |
|---|---|---|
| `retryableBackoff` | Transient: network, rate-limit, service unavailable, authentication | Increment `retry_count`; leave in outbox. If `CKError.retryAfterSeconds` is set, the caller honours it as a minimum delay floor before the next push cycle. |
| `reclaim` | Zone or change token invalid (`zoneNotFound`, `userDeletedZone`, `changeTokenExpired`) | Increment `retry_count`; surface `reclaimNeeded` to caller. Caller must re-create the zone or clear the server change token before the next push attempt. |
| `conflict` | `serverRecordChanged`: server holds a newer version | Increment `retry_count`; leave in outbox. The pull cycle resolves the conflict via LWW before the next push attempt re-pushes the same entry. |
| `permanent` | Quota exceeded, record size exceeded, programming / configuration error | Set `is_parked = 1`; exclude from future `readBatch` calls. Entry is visible via `OutboxStore.parkedEntries()` for diagnostics. No further push attempts. |

The receipt's `pushed` count equals the number of records that received a
`.success` result: not the total sent. Entries that fail with any posture
are NOT counted as pushed (B-2).

Whole-batch transport failures (network outage or authentication error
before CloudKit processes any records) still throw `SyncError.transportFailure`
to the caller; no per-record classification runs. All outbox entries survive
intact for the next push cycle.

The `retryAfter` value from `CKError.retryAfterSeconds` on `requestRateLimited`
errors is surfaced in the `CKErrorClass.retryableBackoff(retryAfter:)` case.
`RetryPolicy.delay(forAttempt:suggestedRetryAfter:)` uses it as a hard floor:
the computed exponential backoff is never shorter than the server's instruction.
The poll scheduler bounds the resulting floor to the idle-tier interval (300 s),
ignoring NaN suggestions before applying the policy.

The push path turns the same hint into a minimum delay before the next push
cycle. Across one batch, the largest usable hint among the `retryableBackoff`
failures is taken. NaN, zero and negative hints are not usable and are ignored.
The hint is capped at the idle-tier interval (300 s) by the clamp the poll
scheduler applies to its backoff floor. The capped value is carried on
`PushOutcome.retryAfterFloorMs`. The engine keeps it as a pending floor. The
next push cycle, whether an explicit `push()` or one started by the outbox drain
debouncer, waits that long before it starts (before its pull and before any
CloudKit call), then clears the floor, so the floor applies once. The wait is a
duration, not a deadline, so it reads no wall clock. `disable()` discards a
pending floor. If `disable()` runs during the wait, the wait runs to its end and
the waiting push then fails with `notEnabled`, even if the engine is enabled
again before the wait ends. A batch with no usable hint changes nothing: no
wait is armed, and the debouncer's coalescing and the
transport-failure backoff are unchanged.

## § 7: Conformance requirements

### Public CloudKit integration-test support (Swift-only)

`ConvergenceKitCloudKitTestSupport` is a public, integration-test-only product
(S-262; Swift-only under Playground Rule 9). A consumer imports it plainly,
without `@testable`, to exercise two real `CloudKitSyncEngine` instances over a
shared in-process `CloudZoneFake`, with no network or iCloud container. Its
Sendable `TwoEstateFixture` actor takes the caller's two already-open `Storage`
values (including wrappers), a shared fake and each estate's manifest. It retains
those exact handles and manifests. The default manifest and default in-memory
storage factory remain available; a caller can supply its own schemas and
distinct manifests instead. No shipping engine test initializer, SPI or public
internal-actor signature is added.

`setUp()` injects the fake before enabling each engine. Automatic outbox-drain
pushes remain enabled by default. `detachAutomaticPush()` idempotently detaches
that setup-created drain on both fixture engines; call it immediately after
setup, before writes or arming faults, when transport must be explicit. It does
not cancel arbitrary concurrent pushes or act on replacement engines returned
by `restartEngine`. The restart helper returns a fresh enabled engine with its
drain already detached and does not replace the fixture's engine properties.
Callers retain, drive and disable that replacement directly.

The public helpers support local writes with the existing own-entry outbox wait,
explicit push/pull through the engines, user-row and sync-meta queries, restart
simulation and convergence rounds. A Sendable, Equatable `ConvergenceReport`
exposes per-estate push/pull counts and their totals; pull counts include only
the rounds' explicit pulls, not pulls inside `push()`. `FixtureError` exposes
write-wait and convergence-mismatch cases; the sync-meta assertion helper records
Swift Testing issues rather than throwing the mismatch case. It compares primary
keys, packed HLCs and deletion flags, not full-width wire HLCs or user values.

`CloudZoneFake` has a public empty initializer, fault attachment, record setup and
inspection helpers, call counters and `CloudKitDatabaseProtocol` witnesses.
It stores slot and data records together; zone fetches return the full current
zone and a nil token. Object-identity CAS and HLC-aware data merging are test
approximations, not full CloudKit emulation or atomic rollback. The Sendable
`FaultInjector` actor queues `FaultScript` values FIFO by `FaultTarget`, exposes
whether all queues are empty, and consumes each fault once per eligible call.
Slot-only saves never consume data-save faults. Partial-batch scripts fail the
first requested number of data records, merge the remainder and leave failed
outbox entries for retry. Existing engine behaviour contracts remain unchanged.
Signatures and a caller-owned-storage usage example are in INTERFACE § 2.

Green tests: `ConvergenceKitCloudKitTests/CloudKitTestSupportPublicTests` uses
plain imports, custom caller schemas and manifests, A-to-B replication, a consumed
pull fault and retry, per-estate report counts, and an idempotently detached drain
that leaves a partial-batch fault for the explicit push and retry. Existing
`ConvergenceScenarios`, `CrashRecoveryTests`, `WriteLocalOutboxWaitTests` and
`SlotFencingScenarios` retain their coverage; `AutoPushOnWriteTests` preserves
setup's automatic push and restart behaviour.

### Federation observer-drain wait (test support, both ports)

Test support, not production API: Swift ships it as the
`ConvergenceKitFederationTestSupport` product and Rust behind the crate's
`test-support` feature (`convergence_kit::test_support`), which default builds
leave out. It lets a test prove that a write was not queued: after the wait, an
empty Federation outbox means the write was handled and not captured, not that
it was still in flight.

The wait takes the storage, the manifest of the Federation engine enabled on
that same storage instance, one marker per push-eligible table (direction not
`pullOnly`) and a timeout. It is marker based. Each push-eligible table has one
observer worker that handles its changes in order, and the storage hands a
change to the observer before the write call returns. The wait writes each
marker row with local origin, polls `_fed_outbox` (sleeping between reads,
never spinning) until every marker's entry is queued, then deletes those
entries in one transaction.

Guarantee: when the wait returns, every change made by a write call (a
row-store write or a `transaction` call) that returned before the wait was
called, on every push-eligible table of the manifest, has been handled by that
table's observer worker, and the worker's outbox append transaction has
finished. No marker entry remains in `_fed_outbox`. A write whose call had not
returned when the wait began is not covered. The marker rows and their
`_fed_sync_meta` rows stay in storage.

Refusals, all before any write, in this order: a push-eligible table without a
marker (the first in manifest order), a marker key that is not a UUID, and a
marker key that `_fed_outbox` already holds in either UUID spelling. A marker
the table's outbound path does not ship (withheld by the authoriser,
storm-killed by projection, or fenced) times out, naming the first marked table
whose entry did not appear. Swift rethrows a storage error unchanged; Rust
returns it as `Storage { detail }`. A schema-free barrier inside PersistenceKit,
an exception that covers only PostgreSQL, and a production API were each
refused (S-318). Signatures are in INTERFACE § 2.

Green tests, twins by name: Swift
`ConvergenceKitFederationTests/FederationObserverDrainTests` and Rust
`federation_observer_drain_tests` (`drain_wait_returns_after_every_earlier_change_is_queued`,
`drain_wait_refuses_a_manifest_table_without_a_marker`,
`drain_wait_refuses_a_non_uuid_marker_key`,
`drain_wait_refuses_a_marker_key_already_queued`,
`drain_wait_times_out_when_the_marker_is_not_shipped`).


**C-1 (lifecycle gate):** `push`/`pull` before `enable` raise
`notEnabled`; a second `enable` raises `alreadyEnabled`; `disable` is
idempotent and leaves `state == disabled` unless an `enable` is queued
behind it (I-1, I-2).

**C-2 (round-trip convergence):** with two estates over the same
manifest, a one-shot push from A followed by a pull on B leaves B's
storage matching A's writes for every `bidirectional` table.

**C-3 (direction respected):** a `pushOnly` table never accepts inbound
changes; a `pullOnly` table never ships local changes (I-5).

**C-4 (conflict policies):** `lastWriterWinsByHLC`, `appendOnly`,
`localWins`, and `remoteWins` each behave per B-4 on the conformance
fixtures.

**C-5 (kit/schema gate):** an inbound record with a mismatched `kitID` is
rejected and counted as a conflict (I-4). An inbound record whose
`schemaVersion` is strictly older than the receiver's is rejected and counted
as a conflict. An inbound record whose `schemaVersion` is strictly newer than
the receiver's is enqueued in the pending-skew queue, not counted as a conflict,
and not applied to storage. In no case does a rejected or held record mutate the
user table (I-4, B-2, B-10).

**C-6 (None semantics):** the None backend's `push`/`pull` return
`SyncReceipt.empty` when enabled and `subscribe` never emits (B-1).

**C-7 (Federation authentication):** a message with an invalid signature
is rejected at pull and its records do not apply (I-7).

**C-8 (wire round-trip):** every `TypedValue` case round-trips through
`SyncValueMap` / `SyncValueBox` and the Rust version agrees with the Swift version on the discriminated encoding (B-5). A `timestamp` payload is decoded under the exact-text rule of B-5 in both ports: an integer value with a magnitude of at most 2^53, an exponent whose magnitude as written is at most 127, and `-0` read as 0; there is no digit-count limit. The Rust millisecond-to-second unit rule of B-5 is part of the same round-trip, and the shared timestamp-unit vectors (`packages/kits/ConvergenceKit/timestamp-unit-vectors.json`) pin the instant, truncation and boundary cases in both ports. Both ports execute the `wireToMillis`, `wireRefused` and `millisToSeconds` sections. The `programmaticBoxAccepted`, `programmaticBoxRefused`, `millisRoundTrip` and `millisRoundTripRefused` sections are Rust-only: Swift uses `Date`, not a programmatic `Int64`-seconds box. The `CKRecordMapping.packed()` /
`unpacked()` round-trip is lossless within the CloudKit wire layout
(physical 48b | logical 12b | node 4b) as specified in B-6; this layout
is distinct from `SubstrateTypes.HLC.packed` (node 8b | logical 16b |
physical 40b) and the two are never applied to the same side-table column.

**C-9 (echo suppression):** an inbound write from `applyInbound` does not
re-enter the outbox. After a push-pull cycle, the receiving side has zero
pending outbound entries attributable to the received records (I-10).
Writes issued by the `postApplyIntegrityHook` carry `origin == .local` and
are NOT suppressed: they propagate outbound normally (I-3).

Green tests (Federation): `ConvergenceKitFederationTests/EchoSuppressionTests`
("applyInbound does not re-enter the outbox) echo suppression active",
"local writes still appear in outbox after applyInbound (no over-suppression)",
"push-pull cycle: receiving side produces zero outbox entries after applying
inbound"; `ConvergenceKitFederationTests/IntegrityHookTests`: "R3-2: hook
writes carry origin == .local and flow into the outbox".

**C-10 (fieldLevelLWW):** given two `fieldLevelLWW` tables on
separate estates, concurrent writes to disjoint columns by each side both
survive merge, neither side's write is lost regardless of apply order
(commutativity). `ColumnHLCMap` JSON encodes with a top-level `entries` key,
each column mapped to a `PackedHLC` with camelCase field names; Rust
`BTreeMap` produces alphabetical key order: both legs parse each other's
output (B-8, wire parity).

Green tests (Swift unit): `ConvergenceKitTests/ColumnHLCMapTests` ("merge:
disjoint columns) all survive", "merge commutativity: A.merge(B) == B.merge(A)")
and `ConvergenceKitTests/FieldLWWMergeTests` ("disjoint columns: both survive
merge with different local HLCs");
`ConvergenceKitConformanceTests/ColumnHLCMapConformanceTests`: "decodes Rust
golden JSON: single column", "decodes Rust golden JSON: multiple columns
alphabetically ordered (BTreeMap)", "ConflictPolicy.fieldLevelLWW decodes
from Rust golden JSON". Rust: `wire_format_tests::column_hlc_map_serde_json_roundtrips`,
`column_hlc_map_json_has_entries_key`, `column_hlc_map_hlc_uses_camel_case_keys`.

**C-11 (column projection):** given a manifest with
`excludedColumns = ["derived"]` on a table:
- An outbound update that changes ONLY `"derived"` is not enqueued (storm kill).
- A peer that sends `"derived"` in an inbound record: the column is dropped
  before `applyInbound`; the local value of `"derived"` is not overwritten.
- A `SyncedTable` with non-empty `excludedColumns` round-trips losslessly
  through JSON; a legacy JSON payload without `"excludedColumns"` decodes to
  an empty set (backward compat). Empty `excludedColumns` is omitted from JSON.
- Delete events propagate regardless of `excludedColumns`.

Green tests: `ConvergenceKitFederationTests/FederationOutboundProjectionTests`,
"update with all-excluded columns does not enter the outbox" (storm kill
outbound), "update with some non-excluded columns still enqueues a stripped
record" (partial outbound strip), "delete is enqueued even when excludedColumns
covers all app columns" (delete unaffected);
`ConvergenceKitFederationTests/FederationInboundProjectionTests`, "inbound
excluded columns are dropped, peer-sent derived value does not overwrite local"
(inbound drop); `ConvergenceKitFederationTests/ExcludedColumnsRoundTripTests`,
"excludedColumns survives JSON encode/decode", "JSON without excludedColumns decodes with empty
set (backward compat)" (manifest round-trip).

**C-12 (tombstone matrix):** for both CloudKit and Federation
backends, the LWW gate applies to deletes symmetrically with upserts. A stale
delete (incoming HLC < stored live sync HLC) leaves the row intact; a
delete below a stored tombstone HLC applies and keeps the larger tombstone HLC;
a newer-or-equal delete hard-deletes the row and writes the delete HLC to the
sync-meta side table (`_ck_sync_meta` / `_fed_sync_meta`, `is_deleted = 1`) so subsequent
stale inserts for the same `(table, rowKey)` are gated: a deleted row cannot
be silently resurrected (B-4, B-9), including a row deleted earlier in the
same pull batch: each record for a row gates against the sync HLC that earlier
records for that row in the pull left. A `SyncRecord` with `event == .delete`
serialises `syncDeleted: true` in JSON; the receiving side routes it through the
tombstone apply path rather than a normal upsert.

Green tests: `ConvergenceKitCloudKitTests/TombstoneLWWTests`, "stale delete
does not remove a newer local row", "newer delete removes the local row",
"tombstone HLC persists in _ck_sync_meta with is_deleted=1 after hard-delete",
"stale resurrect rejected: insert with HLC older than tombstone is dropped
(A6)"; `ConvergenceKitFederationTests/FederationTombstoneTests`, "tombstone
HLC persists in _fed_sync_meta with is_deleted=1 after hard-delete (A6)",
"stale resurrect rejected: insert with HLC older than tombstone is dropped
(A6)", "SyncRecord with syncDeleted = true round-trips through JSON (C-8 wire
parity)"; Rust: `federation_lww_tests::stale_delete_does_not_remove_newer_local_row`,
`newer_delete_removes_local_row`. The same-batch case, in the integration
group, each test running one `pull()` that carries both records: Swift
`CloudKitBatchDeleteThenUpsertTests` (`deleteThenUpsert`,
`upsertDeleteStaleUpsert`), `CloudKitAppendOnlyInsertThenDeleteTests` and
`FederationAppendOnlyInsertThenDeleteTests` (`insertThenDeleteInOnePull`); Rust
`federation_batch_delete_then_upsert_lww`,
`federation_batch_delete_then_upsert_append_only`,
`federation_batch_delete_then_upsert_field_level_lww` and
`federation_append_only_insert_then_delete_in_one_pull`. The per-record case
(two `applyInbound` calls, no `pull()`): Swift
`FederationBatchDeleteThenUpsertTests`.

**C-13 (durable pipeline):** the CloudKit outbound queue (outbox)
and the server change token survive process death. On restart, the engine drains
pending outbox entries and the receiving estate converges without duplicate
application (idempotent under LWW). Token loss causes a re-pull from the
beginning of the zone's history, which is idempotent under LWW. CloudKit-backend
specific; exercised through the CloudKit test harness, `CloudZoneFake` (an
in-process zone that persists across engine-init boundaries) driven by
`TwoEstateFixture` over InMemory storage.

Green tests: `ConvergenceKitCloudKitTests/CrashRecoveryTests`, "(1) outbox
survives crash before drain, drains on restart, peer converges", "(3) re-pull
after crash before token persist is idempotent under LWW".

**C-14 (slot fencing):** a device whose `(slot, epoch)` has been
superseded by eviction receives `reenrollRequired` BEFORE any outbox entries are
read or applied (B-13, § 6). On re-enrollment, the eligible surviving pending
outbox entries (those whose keys no expunge fence names, B-19) are re-minted
under the new `(slot, epoch)`, so their row HLCs carry the newly claimed node
identity. The re-minted records then propagate to the remote estate and
both sides converge. The re-mint makes no claim about records already delivered
before a confirmation failure. An enable-time supersession (B-13 item 5) re-mints
the same way inside `enable()`, before any push or pull under the superseded
node-ID. CloudKit-backend specific.

Green tests: `ConvergenceKitCloudKitTests/EpochFenceTests` ("fence-epoch-mismatch:
stale epoch → reenrollRequired before outbox read"; `ConvergenceKitCloudKitTests/RemintTests`:
"remint: re-enrollment changes all outbox entry nodeIDs";
`ConvergenceKitCloudKitTests/CrashRecoveryTests`)
"(4) crash during slot heartbeat: fence verification correct after restart";
`ConvergenceKitCloudKitTests/EnableEpochReenrollmentTests` (same-slot higher
epoch, slot change, unchanged epoch, fenced key excluded, remint failure and
retry, claim failures at enable).

**C-15 (skew-queue hold and replay):** given a record in the cloud
with `schemaVersion` = N+1 and a receiver with manifest `schemaVersion` = N: the
record is held in `_ck_pending_skew` (or `_fed_pending_skew`) during pull and
does not appear in the user table; on disable/re-enable with manifest
`schemaVersion` = N+1, the record is replayed through `applyInbound` and
appears in the user table; the queue entry is deleted after successful replay;
the outbox stays empty after replay (echo suppression, I-10).

Green tests: `ConvergenceKitTests/SkewReplayTests` ("drainReady: returns only
entries matching currentVersion", "payload round-trips: SyncRecord survives
encode→store→decode"; `ConvergenceKitCloudKitTests/SkewIntegrationTests`)
"hold-then-replay: future-schema record held during pull, applied on re-enable",
"echo-suppressed: replayed records do not re-enter outbox", "event emission:
pull emits recordsHeldForMigration for future-schema records".

The conformance fixtures run with InMemory PersistenceKit underneath.
None, Federation and CloudKit all run them unconditionally; CloudKit
conformance is not gated on a configured container, because its tests
(including C-12, C-13 and C-14) run against `CloudZoneFake` and
`TwoEstateFixture`. Only the performance suites are gated, on
`MOOT_PERF_BENCH=1`; the SecretSync live-CloudKit proof configuration stays
disabled unless its proof environment is supplied. Live-CloudKit and
physical-device proofs run in the signed hosts `U3SignedHost` and
`U7LiveProofHost`, outside the SwiftPM suite. The suites run through
`make test-one DIR=packages/kits/ConvergenceKit` (Swift) and
`make test-one DIR=packages/kits/ConvergenceKit/rust` (Rust).

**C-16 (derived transport and composition evidence):** the derived manifest is
exercised through isolated estates using the Swift CloudKit test transport and
Rust Federation. Coverage includes delivery order, restart/duplicate replay,
failed-hook recovery without another pull, policy refusal and applied sensitivity
retractions. Real CloudKit container/device, iOS hardware and shipping
model-quality qualification are not part of this contract. Optional cross-server
Federation deployment via a non-Apple server requires separate qualification.

**C-17 (side-schema ensure is schema-only):** `CKSideSchema.ensure(storage:)`
writes no row data; neither it nor `CloudKitSyncEngine.enable(manifest:storage:)`
fills a NULL `sync_hlc_wire`. Enable may still update sync metadata through
existing schema-skew replay. A NULL wire reads as no HLC. Swift only (B-12).
No raw SQLite-file sync is part of this contract.

**C-18 (outbound expunge fence):** the B-19 gates run in the CloudKit Swift suite
and in both Federation suites, Swift and Rust. The per-peer gate runs in the two
Federation suites only, because only Federation hands a batch to each peer
separately. The gates are:

- an insert committed before an expunge, whose observer notification is delivered
  after the drop, is never appended and never sent;
- a batch built before the expunge and checked after it does not send the fenced
  key, and the surviving records are re-signed and sent to each peer;
- a commit between two peers' handoffs removes the key from the later peer's
  payload (Federation only);
- an all-removed paired Federation batch completes as an empty paired push;
- a local update of a fenced key (a scrub) appends nothing;
- CloudKit's re-mint appends nothing for a fenced key;
- the fence survives reopening the storage;
- a re-add under a new key syncs;
- a fence read error propagates from a direct append, is logged and appends
  nothing from an observer, and fails a push with `transportFailure`;
- an empty key list touches no storage; both UUID spellings match; a key already
  fenced counts 0; more than 900 keys are written in chunks, no statement binding
  more than 900 values;
- the fence check and the append share one transaction, so a rollback restores
  both the fence and the outbox.

Green tests: `ConvergenceKitCloudKitTests/CloudKitExpungeFenceTests` and
`ConvergenceKitFederationTests/ExpungeFenceTests` (its tests are in
`ExpungeFenceTests+*.swift`), and the Rust module
`rust/src/federation/expunge_fence_tests.rs` (its tests are in
`rust/src/federation/expunge_fence_tests/`).
