---
title: QueueKit Specification
version: 4.2.1
status: active
date: 2026-12-28
description: "Behavioral specification for QueueKit: invariants, conformance requirements, and the contract it guarantees."
spec_type: kit
authors: MOOTx01 maintainers
relates_to:
  - docs/reference/QUEUEKIT_INTERFACE.md
  - docs/reference/SUBSTRATETYPES_SPEC.md
  - docs/reference/INTELLECTUSLIB_SPEC.md
  - docs/reference/PERSISTENCEKIT_SPEC.md
  - docs/reference/GENIUSLOCUS_ARCHITECTURE_SPEC.md
  - docs/reference/NEURONKIT_SPEC.md
  - docs/engineering/SYSTEM_ENGINEERING_REFERENCE.md#55-brain-layer-ownership-and-dreaming
purpose: |
  QueueKit is a general-purpose fill-and-drain serial job queue. A
  sender submits a Job without knowing who processes it or when; a
  receiver watches, drains the claimable jobs in causal order, and
  replies with a terminal observation. The same four operations
  (send/drain/watch/reply) sit over two interchangeable backends,
  Filesystem (POSIX maildir) and PersistenceKit-backed, plus the InMemory
  configuration (the PersistenceKit backend over in-memory storage), and
  callers cannot distinguish them by observable behaviour. The
  companion INTERFACE document carries the signatures; this
  specification defines the wire/on-disk format the backends share.
---

# QueueKit Specification

## Retained operational checkpoints (1.8.0)

`QueueCheckpointStore` is an opt-in PersistenceKit-backend service for opaque
resumable progress. It uses the existing `queuekit_jobs` columns with lifecycle
value `checkpoint`: these rows are neither runnable jobs nor disposable `done`
receipts. No schema migration is needed. Read, compare-and-swap, and delete are
scoped by job ID and stream. An absent expected payload means insert-if-absent;
an exact old payload is required to replace a row. Payload versions, retry
policy, leases/tokens and domain outcomes belong to the composing kit, not
QueueKit. Generic job pruning must leave checkpoint rows intact.

`delete(id:stream:)` (1.11.0) removes one retained row outright, scoped by the
same (job ID, stream, `status == checkpoint`) predicate as read and
compare-and-swap. It is the seam a composing kit uses when the checkpoint's
SUBJECT is permanently retired: GeniusLocusKit's expunge verb calls it for a
fact-extraction source drawer that is being tombstoned, because the
fact-extraction debt scan excludes tombstoned drawers and would otherwise never
revisit the row to clean it up. Deleting an absent row is not an error; it
returns `false`/`Ok(false)`.

`payloadsByID(stream:ids:)` / `payloads_by_id(&StreamId, &[JobId])` (1.13.0) read
only the named checkpoints, by key, in batched `IN` queries of at most 450 ids
(two bound variables per id, under SQLite's 999-variable default), so the cost
scales with the ids asked for rather than with the stream. The keyed read and
the prefix read select by id alone and apply the stream and `checkpoint` status
fence to the rows returned (1.18.0): with those two equalities in the WHERE,
SQLite walks the stream's whole `(stream_id, status)` index range instead of
probing the primary key. Both the
stream-qualified key and the legacy bare id match, the same as `read`; absent
ids are omitted. `hasCheckpoint(stream:idPrefix:)` / `has_checkpoint(&StreamId,
&str)` answers whether any retained row's logical id starts with a prefix, as
one `limit 1` range probe on the primary key per key form that reads no payload
(it projects `stream_id` and `status` only). The stream-qualified range is
probed first; the bare-id range is probed only when that finds nothing. Both
probes carry the fence in the WHERE as `NOT (stream_id != ?)` and
`NOT (status != ?)`, because the first row of either range may be another
stream's or an ordinary job (nothing reserves the `checkpoint:` id namespace on
enqueue, so such a row can sit inside the stream-qualified range too), and the
negated form keeps SQLite on the primary-key range.

`commit(_:stamp:)` / `commit(&[QueueCheckpointWrite], HLC)` (1.18.0) applies a list
of writes in one serializable transaction or none of them. Each write names an id,
a stream, a precondition (`none`, or the exact payload the row must hold, `nil`
meaning absent) and a payload (`nil` deletes the row). Every precondition is
checked before any row is touched; a mismatch returns `false` and writes nothing.
A duplicate key on an insert is a lost race: the transaction rolls back and the
call returns `false`. `payloads(stream:idPrefix:)` / `payloads_with_prefix(&StreamId,
&str)` (1.18.0) returns every retained row whose logical id starts with a prefix,
with its id, sorted by id, as one primary-key range per key form; its cost is the
rows that match, not the stream.

The row key (1.12.0) is stream-qualified in both ports:
`checkpoint:<stream length>:<stream>:<id>`. The job table's primary key is
the id alone, so two streams that use the same checkpoint id (`state`,
`cursor`) would otherwise collide on insert. Read, compare-and-swap and
delete match the qualified key or the bare id, so rows written before 1.12.0
stay reachable under their stream. A compare-and-swap whose insert loses a
race to another writer (a duplicate key between its read and its insert)
returns `false`, a lost swap the caller re-reads and retries, not an error.

`acquireDrainLease` / `acquire_drain_lease` uses the existing SQLite-directory
stream lease and heartbeats it until release/drop. A failed acquisition returns
nil/None, never permission to reclaim another drainer's jobs. A drainer that
already holds a fresh lease (the same owner token) acquires it again and may
reclaim its own in-flight jobs under it; only another live drainer's fresh
lease bars a reclaim. A stream that
fails the § 6 identifier check, its 176-byte stream bound included, is refused with
`invalidIdentifier` before any lease file is touched, so nil/None never stands
for a lease name the filesystem could not hold. In-memory queues
use a no-op lease; CAS still fences their per-record writes. Unsupported backend
types fail closed. Persistence is never silently replaced with in-memory state.

## § 1: What this package is

QueueKit is a general-purpose, durable, serial job queue. It is not
specific to any one product. The core promise is that **a sender does
not need to know who processes a job or when**: a device queues a Job
it cannot or will not execute itself, and some watcher (the same
device, another machine, a server) claims it, runs it, and records a
terminal observation. The protocol is the contract; the backend
decides where the bits live.

A caller interacts through one Interface type (`QueueKit`) and four
permanent operations (`send`, `drain`, `watch`, `reply`) plus two
inspection reads, `inFlight()` and `completed(streamID:)`, and a bounded,
stream-scoped `purgeCompleted` for retained done jobs (B-10). Behind the
Interface sits one of two interchangeable backends: a Filesystem
backend (POSIX maildir with atomic no-replace rename transitions) and a
PersistenceKit-backed backend (jobs as rows in a `Storage` table). The
InMemory configuration is the PersistenceKit backend mounted on
in-process storage, used for tests and the in-tree serial-lane
consumer. Both backends conform to a single `QueueBackend` protocol,
and the three configurations are indistinguishable to the caller by
observable behaviour.

This package is a **Kit**: it manages durable state (files on disk or
rows in a table) and a job lifecycle (`new → cur → done`). It is not a
pure-function Lib. Determinism is preserved by sourcing all time from
SubstrateTypes' `HLCGenerator` (the caller supplies `now`), never from
a wall clock read inside the engine.

## § 2: Scope

This specification defines:

- The four public operations (`send`, `drain`, `watch`, `reply`) and
  the two inspection reads, the bounded purge of done jobs, and their
  lifecycle and ordering promises.
- The `QueueBackend` protocol contract every backend satisfies, and
  the two conforming backends (Filesystem and PersistenceKit-backed;
  InMemory is the PersistenceKit backend over in-memory storage).
- The job lifecycle state machine (`new → cur → done`) and the
  atomicity, durability, and no-double-claim guarantees that govern
  each transition.
- The supporting type model: `Job`, the identifier types (`JobID`,
  `StreamID`, `SessionID`, `ToolName`), `ArtifactRef`, `CodableValue`,
  `ObservationStatus`, `SignalFile`, and `MissionContext`.
- The conceptual error model and recovery posture.
- The three-way conformance obligation (Swift, Rust, Python) and the
  bit-identity requirement on the Filesystem backend.

This specification does NOT define:

- API signatures: those live in `QUEUEKIT_INTERFACE.md`.
- The byte-level wire format and on-disk filename/JSON encoding is
  pinned by this specification (§ 4, § 7) and the shared
  encoder/decoder in `QUEUEKIT_INTERFACE.md`; both backends, and so the
  InMemory configuration, serialize to it byte-identically.
- `HLC` / `HLCGenerator` semantics: owned by SubstrateTypes
  (`SUBSTRATETYPES_SPEC.md`); QueueKit imports them and never
  redefines them.
- The telemetry sink: owned by IntellectusLib (`INTELLECTUSLIB_SPEC.md`);
  QueueKit only reports `queue.*` samples into it (§ 6).
- The `Storage`, `RowStore`, `StorageObserver`, and isolation-level
  semantics the PersistenceKit backend builds on: those are
  PersistenceKit's (`PERSISTENCEKIT_SPEC.md`).
- Cross-device distribution: an application-layer concern composed over
  ConvergenceKit by the application; QueueKit never imports ConvergenceKit
  (I-10).

## § 3: Position in the kit family

```
SubstrateTypes          PersistenceKit                 IntellectusLib
(HLC, HLCGenerator)     (Storage, RowStore, Observer)  (telemetry sink)
        ▲                       ▲                            ▲
        └───────────────────────┼────────────────────────────┘
                             QueueKit
                                ▲
   ┌──────────────┬─────────────┼──────────────┬───────────────────┐
CorpusKit   GeniusLocusKit   AriaMcpKit   NeuronKit (Rust)   VaultKit, MootIntentKit
                                                             (Swift), the mootx01
                                                             app
```

**Depends on:** SubstrateTypes (for `HLC` and `HLCGenerator`),
PersistenceKit (for the `Storage` surface the PersistenceKit backend and
the InMemory configuration use) and IntellectusLib (the sink the `queue.*`
drain telemetry of § 6 reports into), in both the Swift and the Rust port.
In Rust the PersistenceKit dependency is optional, behind the crate feature
`persistencekit`; a build without it carries the Filesystem backend only.
It depends on nothing else; in particular it does **not** import
ConvergenceKit: distribution is an application-layer concern (I-10).

**Consumed by**, per port:

| Consumer | Swift | Rust |
|---|---|---|
| CorpusKit | yes | yes |
| GeniusLocusKit | yes | yes |
| AriaMcpKit | tests only (the dream runner's `DrainLease` predicate) | yes (reads `DRAIN_LEASE_TTL_SECS` to wait out a held lease) |
| NeuronKit | no | yes |
| VaultKit | yes | no |
| MootIntentKit | yes | no (Apple-only package) |
| the mootx01 application | yes | yes |

LocusKit and NeuronKit name QueueKit in their Swift package manifests only in
comments; neither Swift package depends on it. Sample applications that build
on GeniusLocusKit reach QueueKit only transitively.

- **GeniusLocusKit**: the Brain's `StandingSignalScheduler` owns a single
  `QueueKit` instance backed by the PersistenceKit backend over in-memory
  storage, and uses it as the serial emission lane for one estate's standing
  signals (it imports `QueueKit`, `Job`, `JobID`, `StreamID`, `WireFormat`,
  and `PersistenceKitBackend`).
- **CorpusKit**, a `Corpus` owns a per-corpus `QueueKit` instance (same
  transient in-memory PersistenceKit backend) as its **ingest queue**: a
  Corpus enqueues capture work and drains it on its own bounded worker pool
  (the encode pipeline, see `CORPUSKIT_SPEC.md`). This relocated from
  GeniusLocusKit: the encode queue formerly lived in GLK's `EncodeIntake`;
  CorpusKit is a standalone database substrate and now owns its own ingest
  queue + drain + worker pool, talking to QueueKit directly. GLK only
  orchestrates (it enqueues into the Corpus and coordinates the room rollup).
- **NeuronKit (Rust)**: the autonomic governor mounts the estate's
  `signals` lane. On a SQLite estate it is a `QueueKit` over the
  PersistenceKit backend on a `queue.sqlite` beside the estate, whose schema
  the governor opens on its storage instance (B-9), and the governor builds
  the `signals` `DrainLease` for it. Every other estate (InMemory, Postgres, no storage), and a SQLite estate
  whose queue database fails to open, gets a transient in-memory lane with no
  lease. GeniusLocusKit's serial-lane scheduler acquires the lease before each
  drain, standing down if another live drainer holds it, and drains the lane
  with the stream-scoped drain; when there is no lease it drains without
  one.
- **The mootx01 application**: the `dream` command, in both ports, acquires
  the `dreaming` `DrainLease` before it calls AriaMcpKit's dream runner and
  releases it after, so one process at a time drains the dreaming stream; the
  runner itself never touches the lease. The Rust application's `upgrade`
  command also mounts a `QueueKit` over the PersistenceKit backend directly.
- **AriaMcpKit**: the Rust port reads `DRAIN_LEASE_TTL_SECS` to wait out a
  stream lease held by another process before it reads a held stream as
  settled; it does not acquire a lease. The Swift port uses QueueKit only in
  its tests (`DreamRunnerTests` exercises the `DrainLease` predicate).
- **VaultKit, MootIntentKit (Swift)**: VaultKit's outbound pump and
  MootIntentKit's share-inbox spool each use a `QueueKit` as a durable,
  resumable work queue.
- **One per-estate queue, many streams** (the stream-scoped drain contract).
  mootx01's consumers share **one queue per estate**, discriminated by
  `stream_id` (`encode`, `dreaming`, `signals`), rather than standing up a
  separate queue instance per consumer. Each consumer uses a
  **stream-scoped drain** (the required `drainAvailable(stream:)`, with
  complete and the defaulted `pendingCount(stream:)`, of the stream-scoped
  drain contract) so it claims only its own stream. Recall verbs enqueue the co-recalled
  drawer set under `stream="dreaming"`; the governor (resident) or a
  `mootx01 dream` process run by an operator, a script or the `mootx01 drain`
  finisher (stdio estates; GeniusLocusKit § DUTY_LIFECYCLE) drains that stream
  and hands the items to NeuronKit's dreaming decide.
- **Backend by estate storage class (mootx01 selection, not a QueueKit rule).**
  QueueKit offers all backends (RAM, maildir, SQL, Postgres); mootx01 *selects*
  the one matching the estate so its private, cipher-encrypted control plane is
  confidential and tamper-resistant: an **encrypted SQLite queue DB** beside
  the estate for SQLite estates (separate writer ⇒ no contention with the
  estate's content writer; encrypted; integrity), **Postgres** for Postgres
  estates, **InMemory** for ephemeral. mootx01 does **not** select the maildir
  (a plaintext, injectable POSIX dir is wrong for private estate data): the
  maildir remains available for other SDK consumers.

CognitionKit never imports QueueKit; queue behavior reaches it only through
the kit that owns it. NeuronKit imports QueueKit in its Rust port only, where
the autonomic governor mounts the signals lane and its `DrainLease`; the Swift
NeuronKit does not import it.

## § 4: Invariants

**I-1 (sender ignorance):** a successful `send(_:)` makes the job
durably committed and claimable, without the sender knowing which
process, machine, or session will claim it, or when. Submission and
processing are fully decoupled.

**I-2 (single occupancy):** a job occupies exactly one lifecycle state
at a time, `new` (claimable), `cur` (in-flight), or `done`
(terminal). No job exists in two states simultaneously. On the
Filesystem backend the directory is the authoritative state; there is
no separate in-memory authority. Every publish into `new/`, `claim/`,
`cur/` or `done/` is no-replace: it never replaces another job's file.
This includes reclaim moves from `claim/` or `cur/` back to `new/`.
(The Filesystem backend additionally
uses a transient `claim/` slot during the two-step claim of I-3; a job
mid-claim is still outstanding and counts in the pending frontier
(`pendingCount`, both overloads), so the drain latch never sees it vanish
from both frontiers; a job a failed publish (B-3) leaves in `claim/` stays
pending until the mount-time reclaim, which recovers it, like a crash
mid-claim, exactly as it recovers a `cur/` orphan. A missing `new/` or
`claim/` directory counts zero; any other listing error fails the
`pendingCount` read, `backendUnavailable` in both ports and both
overloads, and `awaitDrain` propagates it.)

**I-3 (no double-claim):** two concurrent drainers against the same
queue never both receive the same job. On the Filesystem backend the
claim is TWO no-replace renames per file: `new/<name>` →
`claim/<32-lowercase-hex>-<name>` (a destination unique to the claim
attempt), then `claim/<32hex>-<name>` → `cur/<name>`. A single direct
replacing `rename(new/<name> → cur/<name>)` is NOT a safe claim and must
never be reintroduced: POSIX mandates that when `old` and `new` resolve to
the same existing file, `rename(2)` succeeds as a no-op, so a losing
concurrent claimer that resolves `old` before the winner's rename
commits and `new` after it receives a duplicate success (observed
deterministically on external APFS volumes). The unique first-step
destination cannot pre-exist, so exactly one caller wins it; every
loser gets ENOENT. Both steps refuse an existing destination. In
particular, step 2 onto an existing `cur/<name>` throws a Rename failure:
the job stays in `claim/` for reclaim, and the existing `cur/` file is
untouched. The 33-char claim prefix (32 hex + `-`) is a
cross-port protocol constant: a claim written by either port must be
reclaimable by the other. In `cur/`, `<name>` is `<HLC>-<stream>-<job id>`;
the `<32 hex>-` prefix exists only in `claim/`. For completion, a `cur/`
name ending in `-` + the requested id is only a candidate: the backend
decodes it and requires its stored job id to equal the requested id exactly
(B-4). The claim name `<32 hex>-<HLC>-<stream>-<job id>`
is the longest name the backend builds, and it always fits NAME_MAX. Its
length is 33 + H + 1 + S + 1 + J, where S and J are the stream id's and job
id's UTF-8 byte counts and H is the sortable HLC, at most 43 characters at
the widest values its field types allow (36 for clock values). NAME_MAX is
255: bytes on ext4, UTF-16 code units on APFS (measured). No scalar takes
fewer UTF-8 bytes than UTF-16 units, so a UTF-8 byte count bounds both. Every
backend therefore refuses at write a job whose S + J exceeds 255 - 33 - 43 -
2 = 177 UTF-8 bytes (§ 6, invalid identifier), and at that bound the claim
name is exactly 255. A job that was written can therefore always be claimed. On the PersistenceKit backend the guarantee
rests on a `.serializable` transaction whose claim update is guarded
by a `status = "new"` predicate.

The PersistenceKit claim is **single-pass and bounded**: one
`drainAvailable(limit:)` mints one batch session id inside one
`.serializable` transaction, selects the first `limit` `new` rows in HLC
order, flips those rows (`status = "new" → "cur"`, stamping that
session) with a status-guarded update by id (in chunks under the 900-value
`IN` bound), then reads back, by the same ids, the rows that now carry that
session, and returns those. The rows the selection read are NOT the claim:
they are what was `new` when the drainer looked. A storage backend
isolates each transaction block but does not promise the blocks run one at
a time (InMemory included, both ports), so two drainers may read the same
frontier before either flips it. The read-back goes
through the id list (primary key), so it costs O(`limit`), not a
`session_id` scan of the table.
This is O(N) in queue depth: the prior per-row claim (one guarded update
per job, each a full predicate scan) was O(N²) and the dominant cost of a
bulk import. No-double-claim still holds: a concurrent drainer mints a
different session, so the two partition the `new` frontier (each row is
flipped to `cur` exactly once, by exactly one session); reading back by
session, not by `status = "cur"`, makes the partition robust under any
isolation model. The batch sharing one session is the basis for the
single-pass completion below.

**I-4 (causal ordering):** claimed jobs are returned in HLC
(`submittedAt`) order: `(physicalTime, logicalCount, nodeID)`
ascending. On the Filesystem backend the filename encoding is
lexicographically sortable so that filename order equals causal order.

**I-5 (opaque payload):** `Job.payload` is opaque bytes; QueueKit
never inspects, parses, or depends on them. The caller encodes its
domain type before `send()` and decodes after `drain()`.

**I-6 (extension fidelity):** `Job.extensions` (an arbitrary tree of
strings, ints, doubles, booleans, nulls, arrays, and nested objects)
survives a `send()`/`drain()`/`reply()` round-trip verbatim, with no
loss, reordering of meaning, or coercion, except that Swift's encoder writes
an integral double without a fraction (`1.0` as `1`, `-0.0` as `-0`), which
every port then reads as an integer (C-9). The PersistenceKit backend stores
the extensions as their JSON text; encoded bytes that are not UTF-8 are
refused with `QueueError.writeFailed` and nothing is written, never stored
as `"{}"` in their place (Swift `PersistenceKitBackend.extensionsText`; the
Rust encoder returns a `String`, which is UTF-8 by construction). On the read
side, a stored job whose extensions do not parse as a JSON object is refused
with `QueueError.decodingFailed` / `DecodingFailed`, never handed out with an
empty map in their place: the PersistenceKit row decode (Swift
`PersistenceKitBackend.decodeRow`, Rust `PersistenceKitBackend::decode_row`)
refuses extensions text that does not parse, and the Filesystem job decode
(Swift `Job.init(from:)`, Rust `job::decode_job`, Python `job.decode_job`)
refuses a job file whose `extensions` is missing or not an object. The same
holds for the payload: the Filesystem job decode in all three ports refuses a
job file whose `payload` string is not base64url, never reading it as an empty
payload (Swift `Job.base64urlDecode`, Rust `job::base64url_decode`, Python
`job.base64url_decode`). A payload string is base64url when every character
before the padding is in the RFC 4648 §5 alphabet (the standard `+` and `/`
are read as `-` and `_`), `=` appears only at the end and never beyond what
completes the final 4-character group, and the unpadded length is not 1 more
than a multiple of 4; unused low bits of the last character are ignored. The
shared fixture `Tests/QueueKitTests/Fixtures/payload_base64url_cases.tsv` pins
the rule in all three ports (C-8). The PersistenceKit backend stores the
payload as a blob, so it has no payload text to refuse. Python raises
`DecodingFailed`, its twin of `decodingFailed`. A refused job is never handed out:
the drain claims before it decodes, so a refused job is already claimed, and
it is retired under B-6. An unclaimed one is never delivered either, because
delivery only happens through a drain. Extensions are bounded in depth: a
value inside them at a coding path longer than 100 (array indices counting;
`extensions.k` is 2) is refused with `decodingFailed` in all three ports
(Swift `CodableValue.maxCodingPathLength`, Rust
`wire_read::MAX_EXTENSION_PATH`, Python `_MAX_EXTENSION_PATH`). Without that
bound Swift's recursive `CodableValue` decode overflowed a 512 KiB
cooperative-thread stack between 200 and 300 levels and ended the process.
On the PersistenceKit row decode the path counts from the stored extensions
object, one level shallower than in a job file, and both ports read the
stored text alike (the first of duplicate keys, the same bound; Swift
`decodeRow`, Rust `decode_row` through `wire_read::extensions_from_text`).

**I-7 (terminal-only signals):** a `reply(...)` carries a terminal
`ObservationStatus` (`.done`, `.doneWithConcerns`, `.needsContext`,
`.blocked`). `.running` is never a terminal status and never appears
in a signal; passing it is rejected before any storage mutation.

**I-8 (deterministic time):** every HLC stamp originates from the
injected `HLCGenerator`; engines never read a wall clock for ordering
decisions. The sanctioned infrastructure wall-clock reads are these, and
no others:

- (a) HLC physical time: the wall time fed to the HLC at completion
  (`complete` and `completeBatch`). The claim step reads no clock.
- (b) Lease liveness and heartbeat: the drain-lease acquire and heartbeat
  in the checkpoint store.
- (c) The Filesystem backend's stale-`tmp/` sweep, which reads modification
  time as a crash-cleanup heuristic only, not for ordering.
- (d) Drain telemetry timing: Swift takes the drain's start and end times
  from the wall clock inside `drain`; Rust takes the epoch time from its
  caller (`now_epoch_secs`) and measures the drain latency with a monotonic
  `Instant`.

Each such site in code carries the comment "SPEC I-8: sanctioned
infrastructure clock read".

The completion stamp follows R-295. Only the Filesystem backend stamps
completions (`complete` and `completeBatch` / `complete_batch`, read (a)
above); PersistenceKit completion is a row update that takes no stamp. The
stamp is the successor of the generator's last stamp: when the wall time is
later than the last stamp's physical part it is that wall time with logical
0; otherwise the logical counter goes up by one, and at Int32.max it carries
into the next millisecond (physical + 1, logical 0), so the physical part
may run ahead of the wall clock. It never wraps or repeats. Swift and Rust
take it from SubstrateTypes' `HLCGenerator.send`, one generator per backend
instance (Swift `HLCBox`, Rust `CompletionClock`); Python, which has no
SubstrateTypes port, applies the same rule in `queuekit/advance_hlc.py`. A
last stamp with no representable successor (physical Int64.max, logical
Int32.max) is refused as Counter exhausted (§ 6, B-4).

Monotonic reads are not wall-clock reads. A monotonic read never feeds an HLC
stamp or an ordering, and it is not on the list above. The monotonic reads are
the claim-wait deadlines in both ports (Swift `ContinuousClock` in
`QueueKit.swift`, Rust `Instant` in `backend.rs`), the Swift lease-heartbeat
timer schedule (`DispatchTime` in `QueueCheckpointStore.swift`), and the Rust
drain latency (`Instant` in `facade.rs`). Each such site in code carries the
comment "SPEC I-8: monotonic read, not a wall-clock read (<purpose>)", where
the purpose is the claim-wait deadline, the lease heartbeat timer, or the drain
latency.

**I-9 (backend opacity):** the two backends and the InMemory
configuration (the PersistenceKit backend over in-memory storage) are
observably indistinguishable through the public Interface. Adding a third backend
is additive: it conforms to `QueueBackend` without changing the
public API or existing conformances.

**I-10 (no sync dependency):** QueueKit never imports ConvergenceKit
and is unaware that cross-device sync exists. Distribution is an
application-layer concern: an application that wants jobs to cross
devices composes QueueKit with ConvergenceKit itself. This mirrors
substrate invariant I-13: federation is an access-surface concern, not a
substrate one.

## § 5: Behavioral contracts

**B-1 (send durability):** `send(_:)` does not return until the job is
durably committed and visible to a concurrent `watch()` / `drain()` on
any backend instance pointing at the same root or `Storage`. It either
commits the job or throws; it never returns having done neither. On
the Filesystem backend durability is `O_CREAT|O_EXCL` → write → fsync →
close → no-replace `rename(tmp→new)` → fsync(new dir); the job becomes
claimable only after the rename succeeds. Both `write` and `writeBatch`
use this no-replace publication: a filename collision throws a Rename
failure, removes the unpublished tmp file, and replaces nothing. This
check sees only `new/`: a same-name job already in `cur/` or `done/` is
protected by a later claim, reclaim or completion refusal, not by a
queue-wide duplicate-id check at write. On the PersistenceKit backend it
is a single bare `rowStore.insert` with `status = "new"` (deliberately not
transaction-wrapped, so the observer wake window stays minimal).

**B-2 (drain claim + ordering):** `drain(limit:)` atomically claims at
most `limit` of the currently-claimable jobs, the oldest in HLC order,
transitions each to in-flight before returning, and returns the
`(Job, SessionID)` pairs in HLC order (I-4). If nothing is claimable it
returns an empty array without blocking. A caller that wants the whole
backlog repeats the call until the result is empty. The claim is bounded
because an unbounded claim of a deep queue (a 1.2M-drawer import queues
700k+ jobs) holds every job in memory, shows no progress until the whole
batch is done, and loses the whole batch's in-flight work if the process
stops; with a bounded claim a stopped process holds at most one batch and
every unclaimed job is still `new`. `limit <= 0` claims nothing. The
stream-scoped claim `drain(stream:limit:)` is bounded the same way, and
claims only jobs of that stream: every other stream's jobs stay `new` and
claimable. The backend method behind it (`drainAvailable(stream:limit:)`,
Rust `drain_available_for_stream`) is a required protocol / trait member
with no default in either port, because a default built on the all-streams
claim would claim every stream's jobs and leave the ones it does not
return claimed (in flight); a backend that omits it fails to compile.
Backends' own watch loops and pumps use `QueueClaim.defaultBatchLimit`
(Rust `DEFAULT_CLAIM_BATCH_LIMIT`), 2,048.

**B-3 (watch liveness):** `watch(handler:)` invokes `handler` for each
newly-claimable `(Job, SessionID)` pair as jobs arrive, in HLC order
within each batch, and does not return until cancelled. The underlying
wake source depends on the port, the platform and the build configuration.
Swift Filesystem uses kqueue on Darwin; on Linux it uses inotify and falls
back to a 200 ms poll when inotify cannot be set up (watch limit exhausted,
a filesystem without inotify); on any other platform it polls every 200 ms.
Rust Filesystem is evented by default: the `watch` feature is a default
feature, so the `notify` crate's watcher (inotify on Linux, kqueue or
FSEvents on macOS) is the wake source, and the backend falls back to the
200 ms poll when that watcher cannot be set up at run time. A build without
the `watch` feature (`--no-default-features --features filesystem`) polls
every 200 ms. PersistenceKit uses a `StorageObserver` in both ports.
In all cases the wake is a signal only: spurious, early, or coalesced
wakes are permitted, and the authority on what is actually claimable
is `drain()`, which a watch wake always re-reads through. A wake that
finds nothing drains to empty harmlessly. **Fail-closed drain:**
a `drainAvailable(limit:)`/claim **error** during the drain loop PROPAGATES,
it must NOT be collapsed to an empty batch. A swallowed claim error would
make a backend fault look identical to "queue empty" and end the drain
pass silently, stranding committed jobs. An error thrown by `handler`
propagates the same way. The first such error ends `watch`, which throws
(Swift) or returns `Err` (Rust) with that error; no later wake retries it,
and the caller decides whether to start a new watch. This holds on every
watch path in both ports: Swift Filesystem on the kqueue, inotify and
200 ms poll paths (the drain closure rethrows and each watcher loop
rethrows what it throws); Rust Filesystem on the `notify` evented path and
on `poll_watch_loop`, whether that loop is the runtime fallback or the
no-`watch`-feature build (`drain_new_until_empty` uses `?`); and
PersistenceKit in both ports (Swift `drainUntilEmpty`, Rust
`drain_until_empty`). Cancellation ruling: a CancellationError that reaches any Swift `QueueBackend.watch` (`FilesystemBackend.watch` and `PersistenceKitBackend.watch`) while its Task is cancelled is a normal return.
Every other error propagates, including a CancellationError raised while the Task is not cancelled.
**Attach before the initial drain:** every watch attaches its wake source
(or, on the poll path, takes its first directory snapshot) before its
initial drain, so a job written while that drain runs produces a later wake
and is not missed. Both ports hold this: Swift on the kqueue, inotify and
poll paths; Rust attaches its `notify` watcher before draining, and its poll
loop drains on every tick. **Cancellation:** in Swift, cancelling the task
running `watch(handler:)` ends the watch on every path and the call returns
normally. The Rust `watch` is a blocking call with no cancellation contract:
it returns only when the handler or the drain fails or the wake channel
closes, so "until cancelled" does not apply to the Rust port.

**B-4 (reply terminality + signal-before-move):** `reply(...)` rejects
a non-terminal status with `invalidTerminalStatus` before touching
storage (I-7), then records the terminal observation durably and moves
the job to `done`. On the Filesystem backend the signal file is
written and fsynced, then published from `tmp/` to
`done/<job id>.signal` with a no-replace rename **before** the job file
is moved to `done/` with another no-replace rename. A collision at either
publish throws a Rename failure and replaces nothing. If `complete` or
`completeBatch` has published a signal and the job move then fails, it
removes only the signal it just published before throwing, leaving that
job in `cur/` for a retry.

Filesystem completion takes the completion stamp (I-8) once it has confirmed
the job in `cur/` and before anything is written for that job; an id with
no confirmed job takes no stamp (single `complete` throws `jobNotFound` /
`JobNotFound`, batch completion skips it). When the generator's last stamp
has no representable successor (physical Int64.max, logical Int32.max),
`complete` and `completeBatch` / `complete_batch` throw `counterExhausted` /
`CounterExhausted` and write nothing for that job: no signal, nothing in
`tmp/`, the job stays in `cur/`. The generator state is unchanged, so every
later completion of a confirmed job on that backend refuses the same way.
Batch completion throws at the job whose stamp is refused: completions
earlier in the batch stand (signal and job file in `done/`), and the batch's
single trailing `done/` fsync is not reached, as on any error that stops the
batch (a failed write or rename). The PersistenceKit backend takes no
completion stamp and never refuses this way.

**Known divergence (BUG K-555).** A crash between signal publication and
the done move leaves `done/<id>.signal` present and the job still in `cur/`.
Reclaim redelivers the job, but every later `complete` / `completeBatch`
attempt throws `EEXIST` at signal publication and replaces nothing.
`awaitDrain` for that job never returns (the job stays in `cur/`, so
in-flight/outstanding stays nonzero) until the signal is cleared.
Stale-signal reclaim — remove a signal whose job is back in `cur/`
unclaimed — lands with S-39 item 3 in QueueKit 3.0.0, in all three ports,
with a red-first crash-then-remount test. Ruling S-51: no reclaim now, and
an existing signal is never replaced.

On the PersistenceKit backend the single `.serializable` update sets
`status`, `signal_status`, and `artifacts` together. `reply()` on a job
that is not in-flight throws `jobNotFound`.

Filesystem completion treats a `cur/` file whose name ends with `-` + the
requested id as a **candidate**, not a match. `cur/` is shared across
streams, and identifier validation still accepts `-`: stream `x` / job
`a-b` and stream `x-a` / job `b` have the same `-x-a-b` name ending. The
backend reads and decodes each candidate and completes it only when its
stored job id equals the requested id exactly, confirming that equality
**before** writing any signal (the signal still precedes the rename).
Among matching files, including the same id in different streams, it takes
the first in ascending byte-wise name order (oldest HLC first). This
tie-break stays as defence for queues written before the no-replace rule
(S-39 item 2). An undecodable or non-matching candidate is left alone:
no signal, no rename.
Batch completion (`completeBatch` / `complete_batch`) skips it without
counting it as completed; single `complete` throws `jobNotFound` /
`JobNotFound` when no candidate matches. Python has no batch completion.
Filesystem `completeBatch` / `complete_batch` skips an id that has no
confirmed file in `cur/`, including an id already retired earlier in the
same batch, and does not count it: the same id listed twice completes once
and returns 1. The default batch loop (PersistenceKit and InMemory) throws
`jobNotFound` / `JobNotFound` on the first missing or repeated id instead,
after completing the entries before it.

**B-4a (single-pass batch completion):** the PersistenceKit backend offers
`completeSession(_:status:)` (Rust `complete_session`): the completion twin
of the single-pass claim (I-3). It flips EVERY still-`cur` job stamped with a
given batch session to a terminal `status` in ONE guarded bulk update
(`session_id = X AND status = "cur"`), so a drain worker that claimed a whole
batch under one session retires it in O(N), not the O(N²) of N per-job
`reply()` calls. The guard `status = "cur"` leaves jobs already completed
individually (e.g. an undecodable job replied `.blocked` before the batch call)
untouched; artifacts are empty (the batch fast path carries none: a job that
needs artifacts uses per-job `reply()`). Non-terminal status is rejected with
`invalidTerminalStatus` (I-7), as in B-4. It is a PersistenceKit-backend
optimization, not a `QueueBackend` requirement: only that backend drives the
encode drain. The `QueueKit` Interface exposes it as `reply(session:status:)`,
returning the count completed (0 when the mounted backend lacks the fast path,
so the caller falls back to per-job `reply()`).

**B-5 (inspection reads):** `inFlight()` returns the jobs currently in
`cur` state; `completed(streamID:)` returns the jobs in `done` state,
optionally narrowed to one `StreamID`, in HLC order. Both are plain
reads with no lifecycle side effects. `inFlightCount()` and
`inFlightCount(stream:)` return the size of the same `cur` set, whole or
narrowed to one `StreamID`, without reading or decoding any job row; the
PersistenceKit backend answers with one SQL aggregate, so a depth probe polled
in a loop costs the same at a million in-flight jobs as at ten.
`outstandingCount()` and `outstandingCount(stream:)` return the number of
`new` plus `cur` jobs, whole or narrowed to one `StreamID`, as ONE snapshot: a
concurrent reclaim or release (`cur` → `new`) is seen wholly before or wholly
after the read, never half. The await-empty latch (`awaitDrain`) decides on
this count. Two separate reads (pending, then in-flight) are not a snapshot: a
reclaim landing between them makes both read zero. The PersistenceKit backend
answers with one SQL aggregate; the protocol default reads pending then
in-flight, which never misses a job moving forward and is used only by backends
that reclaim before any poll.
`QueueBackend.newestSubmittedAt(stream:)` (Rust `newest_submitted_at`, a backend
read, not on the `QueueKit` Interface) returns the greatest `submittedAt` among
the stream's pending and in-flight jobs (`new`, the Filesystem `claim/`, and
`cur`), or `nil` / `None` when the stream has none; a caller reopening a queue
seeds its one `HLCGenerator` from it so new stamps sort after every job still
queued in that stream. The read covers one stream: it does not span streams,
so it says nothing about the stamps of jobs in any other stream. It is a plain
read: it claims, moves, locks and writes nothing, never reads `done`, and skips
a job that does not decode. The Filesystem backend lists `new/`, then
`claim/`, then `cur/`, the order a job moves, so a job moving forward is never
missed; it also skips a file that disappears between listing and reading, and
any other listing or read error, except a missing directory (read as empty),
is `backendUnavailable` (Rust `BackendUnavailable`). The PersistenceKit backend
runs one query over the stream's `new` and `cur` rows, decodes them, and
answers the greatest stamp, by HLC order, among those that decode. The protocol default throws
`backendUnavailable` (Rust `BackendUnavailable`), because the protocol cannot
list `new` without claiming; it never returns a `nil` that reads as empty.

**B-6 (decode-failure isolation):** on the Filesystem backend a job file
that fails to decode does not abort the drain: the backend attempts a
no-replace move to `done/`, and the remaining files are still processed.
If that move fails, the drain does not throw: it leaves any still-present
refused file in place (`cur/` after an all-streams claim, or `new/` on a
stream-scoped drain) and continues. Every failed move writes one line unless
it returns `ENOENT` and the refused source is gone:

- `EEXIST`: `refused job file not retired: done/ already holds <name>`;
  the existing `done/` occupant is preserved.
- Any other errno N: `refused job file not retired: move to done/ failed (errno N) for <name>`,
  where N is the decimal platform errno.
- No errno (Rust and Python): `refused job file not retired: move to done/ failed (no errno) for <name>`.
  Swift renames always supply an errno.

`ENOENT` is silent only when the refused source is gone. With the source
present (for example, `done/` is missing), it logs the errno-2 line.
A stream-scoped drain (Swift and Rust) decodes the file in `new/` again on
each retry, so a logged failure repeats once per drain pass that retries
the file, with no memory of logged names. An all-streams drain logs once and
leaves the file in `cur/` until reclaim; Python has only the all-streams drain.
The Filesystem backend writes no signal file and sets no status for the
refused job; after a successful move, the refused-job log line is
the only record of it. Only the PersistenceKit backend marks a refused job,
setting `signal_status = "blocked"`.
One malformed file never strands a whole batch. Once the
file has moved, the drain writes one log line naming it, never its content:
`retired refused job file to done/: <name>`. All Filesystem log lines
escape each Unicode scalar outside `A-Z a-z 0-9 . _ -` as `\u{hex}`
(lowercase hex), so a file name cannot forge a line. All use the same sinks:
Swift: OSLog, subsystem `com.mootx01.kit`, category `QueueKit`, error level,
public, `RefusedJobLog` (failure via `RefusedJobLog.write(notRetired:errno:)`,
text from `RefusedJobLog.line(notRetired:errno:)`, errno `Int32`);
Rust: stderr, `[QueueKit] <line>`, internal `refused_log` (failure text
from `refused_log::refused_not_retired_line`, errno `Option<i32>`);
Python: `logging` logger `queuekit`, error level (failure via
`_log_refused_job_not_retired(name: str, err: int | None)`). Ruling R-68;
K-556 widening per a recorded ruling. On the
PersistenceKit backend, in both ports, a claimed row that `decodeRow` /
`decode_row` refuses with `decodingFailed` (unreadable extensions included)
is retired inside the same serializable claim: the update guarded on its
stored `id` value as read (an empty or non-text id included; NULL by
`IS NULL`), the call's `session_id` and `status = "cur"` sets `status = "done"`,
`signal_status = "blocked"` and `artifacts = "[]"`, and leaves its stored
values as they are. That row is where the failed state is recorded. The
job is not handed out, a later drain does not see it, and
`reclaimInFlight(stream:)` (which resets only `cur`) cannot re-run it.
Both ports log the refusal with the job id only, never the stored text,
escaped by the same rule as a file name: `drain refused job <id>: stored row
does not decode (decodingFailed); retired as done/blocked` when the retire
updated a row, and `drain refused job <id>: stored row does not decode
(decodingFailed); the retire matched no row, so it stays in cur` when it
matched none. An id that is not text prints `(id not text)`. Swift writes
these through `RefusedJobLog` (OSLog `com.mootx01.kit`, category `QueueKit`,
public; error level for a retired row, fault level for a retire that matched
no row); Rust writes the same text to stderr as `[QueueKit] <line>`, where
the two cases are told apart by their text (ruling R-68). The other
claimed rows in the batch are handed out.

**B-7 (crash recovery posture):** a job stranded in `cur` / `cur/`
(claimed but never replied to, e.g. a processor crash) is **not**
auto-requeued: re-running a job whose side effects may be
half-applied is unsafe without application knowledge. Stranded jobs
are surfaced through `inFlight()` for the application to resolve. On
the Filesystem backend, files stranded in `tmp/` (a crash between open
and rename, never visible in `new/`) older than the stale threshold
are swept on init, because they were never claimable.

**B-8 (cross-backend equivalence):** for any sequence of operations,
the two backends and the InMemory configuration produce the same
observable lifecycle outcomes (B-1…B-7). They differ only in the durability substrate, not in the
contract.

**B-9 (schema opening, PersistenceKit backend):** before its first read or
write on a PersistenceKit `Storage` instance, a caller registers the QueueKit
schema declaration (`QueueKitSchema`, table `queuekit_jobs`) on that
instance, in one of two forms:

- **create:** Swift `PersistenceKitBackend.openSchema(on:)`, Rust
  `PersistenceKitBackend::open_schema(&dyn Storage)`. Both call the storage's
  `open` with `QueueKitSchema.declaration()` / `QueueKitSchema::declaration()`,
  which creates the table and its indices when they are absent.
- **attach:** when another opener already created the table, Swift
  `storage.openExisting(schema: QueueKitSchema.declaration())`, Rust
  `storage.open_existing(&QueueKitSchema::declaration())`. It validates and
  registers the declaration without DDL (PERSISTENCEKIT_SPEC B-27).

Declarations are per instance (PERSISTENCEKIT_SPEC § 4, the declarations the
readers use): opening the schema on one instance, for example one SQLite
connection, does not declare the table on another instance over the same file
or estate; each instance is opened before its own first read or write. Mounting
the backend (Swift `PersistenceKitBackend(storage:)`, Rust
`PersistenceKitBackend::new`) performs no row operation and opens nothing, so
an undeclared instance is not detected at mount; its first row operation (a
read or write of `queuekit_jobs`) is refused. The InMemory configuration is the
same backend and carries the same requirement. `QueueCheckpointStore` uses its
queue's backend storage and inherits the requirement: each of its row
operations on an undeclared instance is refused the same way. A refused row
operation surfaces as `QueueError` (§ 6), never as an empty queue, a zero count
or nil/None, and a refused `write` or `writeBatch` commits no job.

A call that reaches no row asks the storage nothing about the table and is not
refused: the backend's `drainAvailable` / `drain_available` (either form)
with a zero limit, a `writeBatch` / `write_batch`,
`completeBatch` / `complete_batch` or `releaseJobs` / `release_jobs` of no
items, a checkpoint `commit` of no writes or `payloadsByID` / `payloads_by_id`
of no ids, `acquireDrainLease` / `acquire_drain_lease`, and the bracket of
`withDeferredCheckpoints` / `with_deferred_checkpoints`, which sets the WAL
checkpoint threshold and runs the caller's body. Such a call returning normally
is no evidence that the instance is declared; the opening requirement above
still holds before the first read or write.

**B-10 (purge of done jobs):** Swift
`purgeCompleted(stream:submittedBefore:limit:)`, Rust
`purge_completed(stream, submitted_before_ms, limit)`, and Python
`purge_completed(stream_id, submitted_before_ms, limit)` remove at most `limit`
done jobs of the named stream whose **submit time**, the stored HLC's
`physicalTime` in epoch milliseconds, is strictly before the caller's cutoff.
Swift converts the supplied `Date` with SubstrateTypes' `EpochMillis.from`;
Rust and Python take epoch milliseconds directly. Candidates are removed oldest
submit HLC first (`physicalTime`, `logicalCount`, `nodeID`), returning the
number of jobs actually removed. A nonpositive limit returns zero and touches
nothing (Rust's unsigned limit can only be zero). Repeated calls are
idempotent once no qualifying jobs remain. No stream-id validation is applied,
just as for drains and `completed`; the purge reads neither a wall clock nor
file modification times (I-8).

The cutoff is **not finish time** (S-301). Only done jobs are purged, so a job
submitted before the cutoff but finished after it has no work still needed;
the host chooses the retention window and allows for that. There is no finish
column, schema change or upgrade step. New and cur jobs, other streams, and
retained `checkpoint` rows are never removed.

- **PersistenceKit backend (InMemory included, Swift and Rust):** one
  serializable transaction selects only the ids with `status = "done"`,
  `stream_id = stream`, and `physical_time < cutoff`, ordered by
  `physical_time`, `logical_count`, `node_id`, limited to `limit`. An empty
  selection returns zero. Otherwise a batched `IN` delete of those ids, still
  guarded by exact `status = "done"` and stream equality, returns its deletion
  count. Exact done-status equality excludes checkpoint rows. Refused rows
  retired as `done` / `blocked` (B-6) are done and are purged without decoding
  their contents. A storage failure surfaces as `backendUnavailable` /
  `BackendUnavailable`, never zero.
- **Filesystem backend (Swift, Rust and Python):** list `done/` in sorted name
  order; a missing directory returns zero, while another listing failure
  surfaces as `backendUnavailable` / `BackendUnavailable` / Python `QueueError`.
  Ignore `.signal` names and files that cannot be read or decoded as a `Job`.
  A candidate must match the stream and cutoff, have a job id that passes the
  same path-component check as `complete`, and have `done/<jobID>.signal`
  present. Sort candidates by submit HLC, then filename, and take at most
  `limit`. A job file with no signal is not done and stays (R-321 item 2):
  refused Filesystem files carry no signal and are never purged. Orphan signals,
  including one whose job remains in `cur/`, stay because only job files in
  `done/` are candidates. Unlink each job file **before** its signal: `ENOENT`
  on the job means a concurrent purger won, so skip it without counting it;
  `ENOENT` on the signal is harmless. Other unlink errors surface as
  `writeFailed` / `WriteFailed` (Python `WriteFailed`), preserving the OS error.
  A crash between the two unlinks leaves an inert orphan signal with no listed
  job; unlinking the signal first would strand an unsignalled job that no later
  purge could remove. If at least one job file was unlinked, fsync `done/` once,
  best-effort, also when a later unlink fails.
- **Protocol/trait default:** conformers with no done store of their own remove
  nothing and return `0` / `Ok(0)` (R-315). The Swift declaration is a protocol
  requirement, so a call through `any QueueBackend` dispatches to a conformer's
  override; Rust's boxed backend forwards to its underlying implementation.

**B-11 (claim gate):** a drain may be given a claim gate, an interface
QueueKit defines (Swift protocol `QueueClaimGate`, Rust trait `QueueClaimGate`,
Python protocol) with one question: may a claim start now. QueueKit knows
nothing of what answers it; the program binds it (for moot, to
GeniusLocusKit's `ForegroundGate`). The gate is bound when the queue is built:
an optional `claimGate` init parameter on both Swift backends and on `QueueKit`
(default nil), Rust `with_claim_gate` on both backends and the facade, and
Python `claim_gate=None`. A gated drain asks the gate once before it
claims anything; when the gate answers no, the drain claims nothing and returns
an empty result, every job stays `new`, and nothing is written. A drain given
no gate claims as B-2 says. The gate is never asked while a backend lock or
transaction is held. A watch loop whose pass the gate refused asks again on a
bounded tick of 200 ms; the gate has no wake call. A refused pass reports no
drain telemetry, and `awaitDrain` keeps waiting. Status: not built.

**B-12 (release, non-terminal):** the holder of a claimed job may release it
back to `new` instead of replying: Swift `release(_:session:)`, Rust
`release(&JobId, &SessionId)`, Python `release(job_id, session_id)`. Release
is refused, changing nothing, when the caller does not hold the job. Each
backend checks holding with what it stores. The PersistenceKit backend stores
the claiming session and checks it, as its `completeSession` path does. The
Filesystem backend stores no session: it checks that the job file is in `cur/`
with a matching stored job id, so it cannot tell apart two callers that hold
the same id. All three ports check the same way. A released job keeps its id, stream and submit HLC, so
it is claimed again in its original order (B-2); it writes no observation and
no signal, and it is not done. Work the holder finished before releasing is
recorded by the holder, in the checkpoint store under the job's id (§ Retained
operational checkpoints), before the release; the next claim reads that
checkpoint and goes on from it. B-7 still holds: QueueKit never releases a job
on its own. Status: not built.

## § 6: Error model (conceptual)

All failures surface as `QueueError` (the `MOOTx01Error`-convention
enum owned by this module). Concrete cases and per-language shapes
live in INTERFACE § 4.

| Category | Trigger | Recovery posture |
|---|---|---|
| Directory setup | A maildir subdirectory (`tmp/new/cur/done`) cannot be created on init. | Abort init; surface to caller. |
| Durable write | Encode, `open`/`write`/`fsync`, or the bare `insert` fails, including an insert on a PersistenceKit storage instance where the QueueKit declaration is not registered (B-9); or `new/` and `tmp/` straddle filesystems (`EXDEV`, not retried). | Abort the `send`; job not committed. Surface `writeFailed` / `WriteFailed` from `write` and `writeBatch` (Rust `write`, `write_batch`; the facade's `send` and batch send), carrying the storage error (Swift `underlying`) or its description (Rust). Caller may retry. |
| Rename | A no-replace Filesystem publish fails, including `EEXIST` (destination already exists) or `EINVAL` / `ENOTSUP` from a filesystem without no-replace support; there is no replacing fallback. Benign `ENOENT` races are skipped silently. | Abort the operation; surface `QueueError.renameFailed` (Swift), `QueueError::RenameFailed` (Rust), or `RenameFailed` (Python). B-6 refusal moves are the exception: leave the file in place without throwing and continue the drain. `EEXIST` logs `refused job file not retired: done/ already holds <name>` and preserves the `done/` occupant; any other errno N logs `refused job file not retired: move to done/ failed (errno N) for <name>`; no errno (Rust and Python) logs `refused job file not retired: move to done/ failed (no errno) for <name>`. N is the decimal platform errno; escaped names, sinks and retry frequency are as in B-6. `ENOENT` is silent only when the refused source is gone; with the source present (for example, `done/` is missing), it logs the errno-2 line. |
| Decode | A job file or row cannot be parsed back into a `Job`, including extensions that are missing or do not parse as a JSON object, a job file payload that is not base64url (I-6), an integer field out of its range or not exactly an integer (C-8), and any JSON form C-9 refuses. | Refused with `decodingFailed`. On drain, isolate the bad job (B-6): Filesystem attempts a no-replace move to `done/`; success logs `retired refused job file to done/: <name>`, while `EEXIST` logs `refused job file not retired: done/ already holds <name>` and preserves both files. Any other errno N logs `refused job file not retired: move to done/ failed (errno N) for <name>`; no errno (Rust and Python) logs `refused job file not retired: move to done/ failed (no errno) for <name>`. N is the decimal platform errno and names are escaped as in B-6. `ENOENT` is silent only when the refused source is gone; with the source present (for example, `done/` is missing), it logs the errno-2 line. Every failure stays non-throwing and the drain continues. PersistenceKit retires the claimed row to `done` / `blocked`; do not throw. On inspection reads, skip it. |
| Not found | `reply()` targets a job that is not in the in-flight state. | Surface `jobNotFound`; caller reconciles. |
| In-flight listing | A Filesystem reader of `cur/` lists the directory: `complete`, `completeBatch` / `complete_batch`, `release`, `inFlight` / `in_flight`, the in-flight counts (`inFlightCount` / `in_flight_count`, per stream included) and the reclaim (`reclaimInFlight()` / `reclaim_in_flight`), which also lists `claim/`. | The same rule in all three ports, for `cur/` and `claim/` alike. A missing directory reads as empty: `complete`, `completeBatch` and `release` find no job file and surface `jobNotFound` / `JobNotFound`, the in-flight reads return no jobs and a zero count, and a reclaim reclaims nothing. Any other listing failure surfaces `backendUnavailable` / `BackendUnavailable` (Python `QueueError`) and is never read as empty. |
| Bad terminal status | `reply()` is called with `.running`. | Reject before any storage mutation (I-7). |
| Backend unavailable | The underlying `Storage` is unreachable or fails an operation, including any row operation on a storage instance where the QueueKit declaration is not registered (B-9); or an operation is unsupported by the mounted backend. Covers the storage failures of every PersistenceKit backend operation other than `write` / `writeBatch` (Durable write), of `openSchema` / `open_schema`, and of every `QueueCheckpointStore` operation, with the exceptions the paragraph below names. | Surface `backendUnavailable` / `BackendUnavailable` carrying the storage error's description; caller decides retry vs abort. |
| Stale tmp file | A file lingers in `tmp/` past the stale threshold. | Cleanup heuristic; swept on init, not a fatal error in normal flow. |
| Counter exhausted | A Filesystem completion stamp with no representable successor: the generator's last stamp is physical Int64.max with logical Int32.max (I-8, R-295). The PersistenceKit backend takes no completion stamp. | Refused before anything is written for that job: no signal, nothing in `tmp/`, the job stays in `cur/`, generator state unchanged (B-4). Surface `counterExhausted` (Swift), `CounterExhausted` (Rust and Python). Permanent for that backend's generator: every later completion of a confirmed job refuses the same way. |
| Invalid identifier | A caller-supplied `StreamID`, `JobID`, or other identifier used as a filename component is empty, equals `.` or `..`, contains a path separator (`/`, `\`) or an ASCII control character (0x00–0x1F, 0x7F); or a job's `StreamID` and `JobID` together are longer than 177 UTF-8 bytes (Swift `QueueIdentifier.maxClaimIdentifierUTF8Bytes`; Rust `MAX_CLAIM_IDENTIFIER_UTF8_BYTES`; Python `MAX_CLAIM_IDENTIFIER_UTF8_BYTES`). Every backend, Filesystem and PersistenceKit (InMemory included), checks both at `write` and `writeBatch`; a batch is checked whole, so one invalid job writes nothing. `acquireDrainLease` / `acquire_drain_lease`, which has only a stream, checks its characters and refuses one longer than 176 UTF-8 bytes (Swift `QueueIdentifier.maxStreamIDUTF8Bytes`; Rust and Python `MAX_STREAM_ID_UTF8_BYTES`), the combined bound less the one byte of the shortest job id, so the lease takes exactly the streams a write can carry. The Filesystem backend's `complete` checks the job id's characters, not its length (a job already queued is never refused for its id's length); PersistenceKit `complete` builds no path from the id and checks nothing. | Rejected before any storage mutation. Surface `invalidIdentifier`; caller must sanitise. The lease refuses with the error rather than returning nil/None, which reads as another drainer's hold. The 177-byte bound is what the Filesystem claim name `<32 hex>-<HLC>-<stream>-<job id>` leaves of NAME_MAX at the widest HLC (I-3): 255 - 33 - 43 - 2. The lease temp name `.<stream>.drain.lease.tmp.pid-<pid>-<UUID>` is S + 69 bytes (one byte per sanitised scalar, at most S of them), so at most 245 at the 176-byte stream bound. The lease file names take the stream sanitised, the same in all three ports: each Unicode scalar that is an ASCII letter or digit, `_` or `-` is kept, and every other scalar becomes one `_`. Two streams that differ only in replaced scalars therefore share one lease file. PersistenceKit builds no file name from an id and applies the same bound, so a job is valid on every backend or on none. A `QueueCheckpointStore` checkpoint id has no length bound of its own: it is part of the stream-qualified row key `checkpoint:<stream length>:<stream>:<id>` in the job table, never a file-name component, so the 177-byte bound above does not apply to it (only its stream is checked, at `acquireDrainLease`). |

**Storage failures on the PersistenceKit backend:** in both ports a failure
that the storage raises, the refusal of a row operation on an undeclared
instance (B-9) included, surfaces as `QueueError` and never as a raw
PersistenceKit `StorageError`, and it is never read as an empty queue, a zero
count or nil/None. `write` and `writeBatch` (Rust `write`, `write_batch`)
surface `writeFailed` / `WriteFailed`; every other backend operation,
`openSchema` / `open_schema` and every `QueueCheckpointStore` operation
surface `backendUnavailable` / `BackendUnavailable`, carrying the storage
error's description. The mapping covers only what the storage raises: an error
thrown or returned by caller code that QueueKit runs propagates exactly as the
caller produced it, a `StorageError` included. That is the `watch` handler's
error in both ports, which ends the watch, and the body of Swift
`QueueCheckpointStore.withDeferredCheckpoints` (Rust
`with_deferred_checkpoints` returns its block's value as produced; only a
failure of the WAL bracket itself is `BackendUnavailable`). Failures that are
not storage failures keep their own rows: a stored row that does not decode is
Decode, an identifier the check above refuses is Invalid identifier, and in
Rust a failed subscription to the storage observer in `watch` is
`WatcherFailed`.

**Telemetry depth accuracy:** every drain (`drain(limit:)` and
`drain(stream:limit:)`) reports `queue.*` samples into IntellectusLib, at most
once per 30 seconds, in both ports: Swift through `reportQueueStats`
(`QueueKitTelemetry.swift`), which `QueueKit.drain` calls; Rust through the
facade's `report_drain_stats`, which `QueueKit::drain` and
`QueueKit::drain_for_stream` call. The self-report path must NOT report
`queue.depth = 0` when the `pendingCount()` read fails. A fabricated zero is
indistinguishable from a genuinely empty queue and would signal "all drained"
when the actual state is "could not read the depth". On a `pendingCount` read
failure no `queue.depth` metric is emitted; instead a `queue.depth_unavailable`
counter (value 1) is emitted, and the depth-derived metrics are suppressed for
that cycle: `queue.idle_nonempty`, and the `0.0` head-of-line sentinel that
marks "pending jobs, none drained, age unknown". Both ports behave alike here.
When the drain returned jobs, both ports still emit `queue.head_of_line_age_s`
as the age of the oldest drained job, whether or not the depth was read,
because that age does not depend on the depth. The ports differ in two
details that do not change which metrics appear or their values: Swift takes
the drain's start and end times from the wall clock inside `drain`, while Rust
measures the drain latency with a monotonic clock and takes the emission time
from the caller (`now_epoch_secs`); and the order the samples are reported in
within one cycle differs.

## § 7: Conformance requirements

The conformance suite runs across Swift (Filesystem + PersistenceKit),
Rust (Filesystem + PersistenceKit), and Python (Filesystem only: per
the daemon-parity doctrine, Python ships the Filesystem backend only).
The bounded, stream-scoped done-job purge (B-10) is carried by every backend
in those legs, including Python's Filesystem backend and facade.

**Known divergence (2026-10-14), Python Filesystem drain.** The Python
`FilesystemBackend.drain_available()` claims each file with a single direct
no-replace `new/<name>` → `cur/<name>` rename. `EEXIST` with `new/<name>`
gone is a lost race and is skipped; with the source still present it is a
collision and raises `RenameFailed`, leaving both files untouched. It has
no `claim/` two-step claim required by I-3; it takes no `limit` (B-2), performs
no reclaim of orphaned claims, and has no stream-scoped drain. The Python
`QueueKit` has no pending, in-flight or outstanding counts, and the Python
backend has no `newest_submitted_at` (B-5). The
contract above is unchanged: these are defects in the Python port, and
until they are fixed the Python leg covers the byte-identity, decode and
JSON-form requirements (C-7, C-8, C-9) and the single-drainer lifecycle,
not concurrent no-double-claim (C-4).

**C-1 (schema round-trip):** construct a `Job`, `send()`, `drain()`;
the returned `Job` is field-identical to the original, including every
nested value in `extensions` (I-6, B-2).

**C-2 (transition correctness):** after `send()` the job is in `new`
only; after `drain()` it is in `cur` only; after `reply()` it is in
`done` only with the signal recorded. No job is ever observable in two
states at once (I-2, B-4).

**C-3 (signal-before-move):** `reply()` records the signal before the
job reaches `done`; a simulated crash between the two leaves the
signal present and the job in `cur` (B-4).

**C-4 (no double-claim):** N concurrent drainers against M queued jobs
return exactly M jobs in aggregate with zero duplicates, for every
backend. Any duplicate claim is a blocking failure (I-3).

**C-5 (extension preservation):** `Job.extensions` with nested values
survives `send → drain → reply` with no loss or modification (I-6).

**C-6 (failure modes):** Filesystem, a stale `tmp/` file is removed on
reinit with no job lost or duplicated. PersistenceKit: a row stranded
in `cur` is visible through `inFlight()` and is never silently
re-claimed by a later `drain()` (B-7).

**C-7 (bit-identity, Filesystem):** the Swift, Rust, and Python
Filesystem backends produce byte-identical filenames, job-file JSON,
and signal-file JSON for identical inputs. Fixtures are generated from
the Swift version and consumed by the Rust and Python suites. (The
PersistenceKit backend is behaviour-conformant, not byte-identical,
since it stores rows rather than files.)

**C-8 (decode refusal, Filesystem):** the Swift, Rust, and Python job
decoders accept and refuse the same payload strings, row for row of the
shared fixture `Tests/QueueKitTests/Fixtures/payload_base64url_cases.tsv`,
and each refuses a job file whose `extensions` is missing or not an object.
All three ports read an integer field written as a JSON number alike: row
for row of `Tests/QueueKitTests/Fixtures/integer_field_number_forms.tsv`,
each row has one outcome in Swift, Rust and Python. The rule is
SubstrateTypes' whole-number reader (SUBSTRATETYPES_SPEC § 5.15), with the
field's range: every form is read exactly as written, a fraction is refused
at any magnitude (`9007199254740993.5` is refused, never read as
9007199254740993), a whole number above 2^53 written with a point reads
exactly when the field's range holds it (`9007199254740993.0` is
9007199254740993 in all three ports), and a value out
of the field's range is refused, never truncated. Swift and Rust read
through that reader and keep no reader of their own; Python, which has no
SubstrateTypes, keeps `_json_int` to the same rule and the same fixture
(ADR 0292). `priority` is 64-bit in all three ports.
In each port the drain retires a refused job file to `done/` and never
hands it out, and a second drain does not see it (I-6, B-6).

**C-9 (JSON forms, Filesystem):** the job decoders of all three ports and
the signal decoders of Swift and Python (Rust has no signal decoder) read or
refuse a file alike, row for row of the shared fixture
`Tests/QueueKitTests/Fixtures/json_forms.tsv` (its header names the port
each row's reading was measured on):
- the first of duplicate keys wins at every level, keys compared after
  unescaping, so one file lands in one stream in every port;
- NaN, Infinity and -Infinity are refused anywhere in the file;
- an extensions number is an integer only when it is written as one (no
  fraction, no exponent) and fits Int64; written `1.0`, `1e2` or `1e-400` it
  is a Double (`1e-400` reads as 0.0), an integer beyond Int64 is a Double,
  and a number beyond a Double's range (`1e400`, a 310-digit integer) is
  refused; an extensions number written `-0` is the integer 0 (written
  `-0.0` or `-0e0` it is a Double);
- a lone surrogate in a string or key that is read is refused;
- a file nested deeper than 512 is refused anywhere, and a value inside
  extensions deeper than the I-6 bound is refused;
- a value no port reads (an unknown key, a later duplicate) is checked for
  syntax only, so a lone surrogate or a 5000-digit integer there does not
  refuse the file.
- a file is strict JSON (RFC 8259) in strict UTF-8 in every port: a trailing
  comma anywhere (`{"k":1,}`, `[1,]`), a byte-order mark, UTF-16 or UTF-32
  input, and an encoded surrogate are refused.
- an object holding two keys that are equal under Unicode NFC but written
  differently (NFC `é` and NFD `e` + U+0301, `K` and the Kelvin sign U+212A,
  a Hangul syllable and its jamo), compared after unescaping, refuses the
  file, in any object of it, read or not. Two keys written with the same code
  points are a duplicate (the first wins), and NFC-equal keys in two
  different objects are both read. Swift's String compares keys by canonical
  equivalence and Rust and Python by code point, so refusing is the one
  reading all three ports share. A lone surrogate escape in a key stands as
  U+FFFD for this comparison in every port (`\ud800` and `\ufffd` are one
  key). The NFC data is each port's own: Rust's `unicode-normalization`
  crate (0.1.25, Unicode 17), Swift's String (the OS's Unicode version;
  Unicode 17 on macOS 27), Python's `unicodedata` (the interpreter's; Unicode
  16 on Python 3.14). Python refuses an object holding a key with a code
  point its database does not assign beside another non-ASCII key, so it
  never reads a file the newer ports refuse; it may refuse such a file that
  they read (row `nfc_unicode_17_reorder` pins the refusal).
Swift's JSONDecoder accepts a trailing comma, a byte-order mark and UTF-16,
and its Int64 decode accepts any exactly integral number, so every Swift
decode through `WireFormat.decoder` first runs a linear pre-scan
(`WireJSONScan`): it refuses any form that is not strict JSON in UTF-8 and
records, by position, which numbers were written as integers, which
`CodableValue` reads; its per-object key set refuses NFC-equal keys. Rust runs
a linear pre-scan too (`wire_read::scan`): it refuses nesting past 512 and
NFC-equal keys (through the `unicode-normalization` crate, std having no
normalisation), and records where an integer-written `-0` sits in
extensions, which serde_json visits as -0.0 and the reader then writes as
integer 0. Python refuses NFC-equal keys in the `object_pairs_hook` that sees
every object (`unicodedata`), and reads `-0` as integer 0 natively. No
port's pre-scan keeps a per-number copy of a path or key: Rust's `-0` paths
share their prefixes and only the extensions reader records them, and every
port carries the same linearity test (a ~1 MB file of `-0` under a long key,
and `-0` at the deepest nesting).
