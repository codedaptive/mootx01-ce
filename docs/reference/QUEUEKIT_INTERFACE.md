---
status: active
authors: MOOTx01 maintainers
date: 2026-12-28
version: 4.2.1
description: Public API surface for QueueKit in both the Swift and Rust ports.
spec_type: kit
package: QueueKit
languages: [swift, rust, python]
relates_to:
  - QUEUEKIT_SPEC.md  (the contract this interface implements)
purpose: |
  Public API surface of QueueKit: the QueueKit Interface and its four
  operations (send/drain/watch/reply) plus inFlight/completed and the bounded
  purge of done jobs, the
  QueueBackend protocol and its two conformances (Filesystem and
  PersistenceKit-backed; InMemory is the PersistenceKit backend mounted
  on in-memory storage), the Job model and its supporting types, the
  retained-checkpoint store, the drain lease, the drain telemetry, and
  the QueueError enum. Swift and Rust signatures are given; the Python
  parity port (Filesystem backend only) is noted in prose. The
  companion SPEC carries the behavioral contracts (invariants
  I-1…I-10, conformance C-1…C-9).
---

# QueueKit Interface

## Retained checkpoint API

Swift `QueueCheckpointStore.init(queue:) throws` requires a PersistenceKit
backend. `isPersistent` reports backing durability. `read(id:stream:) async
throws -> Data?`, `compareAndSwap(id:stream:expected:payload:stamp:) async throws
-> Bool`, `payloads(stream:) async throws -> [Data]`, and
`delete(id:stream:) async throws -> Bool`,
`payloadsByID(stream:ids:) async throws -> [(id: JobID, payload: Data)]` and
`hasCheckpoint(stream:idPrefix:) async throws -> Bool` expose opaque retained
state. `withDeferredCheckpoints<T: Sendable>(walPages: Int, _ body: @Sendable ()
async throws -> T) async throws -> T` runs `body` with WAL checkpoints of the
store's file deferred to `walPages` pages (PersistenceKit's
`Storage.withDeferredCheckpoints`), so a caller that commits checkpoints at a
steady rate pays one checkpoint per bounded WAL rather than one per commit. `payloadsByID` reads only the named checkpoints (stream-qualified key or
legacy bare id, batched `IN` queries of at most 450 ids, absent ids omitted);
`hasCheckpoint` is a one-row prefix probe that reads no payload.
`commit(_ writes: [QueueCheckpointWrite], stamp: HLC) async throws -> Bool`
applies every write in one serializable transaction or none: preconditions are
checked first and a mismatch returns `false` with nothing written.
`QueueCheckpointWrite(id:stream:precondition:payload:)` carries
`precondition: QueueCheckpointWrite.Precondition` (`.none`, or `.payload(Data?)`,
`nil` meaning the row must be absent; default `.none`) and `payload: Data?`
(`nil` deletes). `payloads(stream:idPrefix:) async throws -> [(id: JobID, payload:
Data)]` returns the rows whose logical id starts with the prefix, sorted by id.
`delete` removes one retained row outright, `true` if a row was present,
`false` (not an error) if none matched, for a caller that permanently
retires the checkpoint's subject (e.g. an expunged source drawer) rather
than leaving the row for a debt scan that will never revisit it.
`acquireDrainLease(stream:) throws -> QueueCheckpointLease?` returns a
heartbeat-owning lease; `release()` and deinitialization release it. It
throws `invalidIdentifier` for a stream that fails the § 2 identifier rules
(176 UTF-8 bytes at most, `QueueIdentifier.maxStreamIDUTF8Bytes`), on every
backend, rather than returning nil.

Rust's `QueueCheckpointStore::new<B: QueueBackend>(queue: &QueueKit<B>) ->
Result<Self, QueueError>` is generic over the mounted backend and, like the
whole `checkpoint` module, is compiled only with the `persistencekit` feature;
it fails closed when the backend is not a PersistenceKit backend.
`read(&JobId, &StreamId)`, `compare_and_swap(&JobId, &StreamId, Option<&[u8]>,
&[u8], HLC)`, `payloads(&StreamId)`, `delete(&JobId, &StreamId) -> Result<bool,
QueueError>`, `payloads_by_id(&StreamId, &[JobId]) -> Result<Vec<(JobId,
Vec<u8>)>, QueueError>`, `has_checkpoint(&StreamId, &str) -> Result<bool,
QueueError>`, `commit(&[QueueCheckpointWrite], HLC) -> Result<bool, QueueError>`,
`payloads_with_prefix(&StreamId, &str) -> Result<Vec<(JobId, Vec<u8>)>, QueueError>`,
`is_persistent()`, `acquire_drain_lease(&StreamId)` and
`with_deferred_checkpoints<T>(wal_pages: i64, block: impl FnOnce() -> T) ->
Result<T, QueueError>` mirror Swift; errors are `QueueError`. `QueueCheckpointWrite { id, stream, precondition, payload }` and
`CheckpointPrecondition::{None, Payload(Option<Vec<u8>>)}` are exported from the
crate root. `QueueCheckpointLease` releases on drop.
In both ports the store works on its queue's backend storage, which carries the
QueueKit declaration under the opening contract (SPEC B-9). A failure the
storage raises in a store operation, including the refusal of a row operation
on an undeclared instance, is `backendUnavailable` / `BackendUnavailable`, never
nil/None or an empty result. Calls that reach no row (`acquireDrainLease`, a
commit of no writes, a lookup of no ids, the `withDeferredCheckpoints` bracket)
are not refused. An error thrown by the Swift `withDeferredCheckpoints` body is
rethrown as thrown, a `StorageError` included; Rust's block returns a value,
which is passed back as produced.
Checkpoint records never appear in the ordinary `drain` or `completed`
results. See [the specification](QUEUEKIT_SPEC.md#retained-operational-checkpoints-180).

## § 1: Package layout

**Swift:** `packages/kits/QueueKit/` (one library target `QueueKit`, one test
target `QueueKitTests`)

- `Sources/QueueKit/QueueKit.swift`: the `QueueKit` Interface
  (send/drain/watch/reply, inspection reads and counts, awaitDrain), maildir
  management, `staleTmpThreshold`
- `Sources/QueueKit/QueueBackend.swift`: the `QueueBackend` protocol and
  `QueueClaim` (`defaultBatchLimit`)
- `Sources/QueueKit/QueueClaimGate.swift`: the `QueueClaimGate` protocol
  (SPEC B-11)
- `Sources/QueueKit/GatedClaimSource.swift`: internal; the gated claim pass
  (`claimIfOpen`) both backends conform to, which the facade's drain and the
  backends' watch loops call
- `Sources/QueueKit/QueueKit+Release.swift` and
  `Sources/QueueKit/QueueBackend+Release.swift`: the facade's
  `release(_:session:)` and the protocol default that throws
  `backendUnavailable` (SPEC B-12)
- `Sources/QueueKit/FilesystemBackend+ClaimGate.swift`,
  `Sources/QueueKit/PersistenceKitBackend+ClaimGate.swift`: each backend's
  gated `drainAvailable` overloads
- `Sources/QueueKit/FilesystemBackend+Release.swift`,
  `Sources/QueueKit/FilesystemBackend+ClaimedFile.swift`: Filesystem
  `release` and the `cur/` lookup it shares with `complete`
- `Sources/QueueKit/PersistenceKitBackend+Release.swift`,
  `Sources/QueueKit/PersistenceKitBackend+ReturnToNew.swift`: PersistenceKit
  `release` and the one `cur`-to-`new` update it shares with `releaseJobs` and
  `reclaimInFlight(stream:)`
- `Sources/QueueKit/FilesystemBackend.swift`: POSIX maildir backend
- `Sources/QueueKit/HLCBox.swift`: internal; the Filesystem backend's locked
  `HLCGenerator`, which stamps completions and refuses with
  `counterExhausted` when a stamp has no successor (R-295)
- `Sources/QueueKit/PersistenceKitBackend.swift`:
  `PersistenceKitBackend`, `QueueKitSchema`, `queueKitTableName`
- `Sources/QueueKit/Job.swift`: `Job`, `JobID`, `StreamID`,
  `SessionID`, `ToolName`, `ArtifactRef`, `CodableValue`,
  `MissionContext`, `WireFormat`, `SignalFile`
- `Sources/QueueKit/ObservationStatus.swift`: `ObservationStatus`
- `Sources/QueueKit/QueueError.swift`: `QueueError`
- `Sources/QueueKit/QueueIdentifier.swift`: `QueueIdentifier`, whose two
  bounds are public and whose identifier check (characters, the combined
  177-byte bound, the 176-byte stream bound) every backend's write and
  `acquireDrainLease` run is internal (SPEC § 6)
- `Sources/QueueKit/DrainLease.swift`: `DrainLease`, the stream-keyed
  heartbeat-TTL drain lease
- `Sources/QueueKit/QueueCheckpointStore.swift`: `QueueCheckpointStore`,
  `QueueCheckpointWrite`, `QueueCheckpointLease` (retained checkpoints)
- `Sources/QueueKit/QueueKitTelemetry.swift`: `reportQueueStats`,
  `QueueLatencyWindow`, `QueueLatencyWindowBox` (drain telemetry into
  IntellectusLib)
- `Sources/QueueKit/RefusedJobLog.swift`: internal; the escaped log lines a
  drain writes for a job it refused: a Filesystem job file retired to `done/`
  or a failed move to `done/` unless `ENOENT` finds the source gone (collision
  or decimal-errno text as in SPEC B-6), a PersistenceKit row retired or a
  retire that matched no row
- `Sources/QueueKit/WireJSONScan.swift`: internal; the strict linear pre-scan
  every `WireFormat.decoder` decode runs first (SPEC C-9)
- `Sources/QueueKit/Watcher.swift`: internal wake source: kqueue on Darwin,
  inotify with a 200 ms poll fallback on Linux, 200 ms poll elsewhere
- `Sources/QueueKit/PrivacyInfo.xcprivacy`: privacy manifest (the stale-`tmp/`
  sweep reads file modification dates), shipped as a target resource
- `Tests/QueueKitTests/`: `AwaitDrainSnapshotTests.swift`,
  `AwaitDrainTests.swift`, `BoundedClaimTests.swift`,
  `ConformanceTests.swift`, `DrainLeaseTests.swift`,
  `FilesystemBackendTests.swift`, `FixtureGenerator.swift`,
  `IdentifierLengthLimitTests.swift`,
  `IdentifierTypeTests.swift`, `InFlightCountTests.swift`,
  `JSONFormsTests.swift`, `PayloadDecodeRefusalTests.swift`,
  `PersistenceKitBackendExtensionsTextTests.swift`,
  `PersistenceKitBackendPostgreSQLTests.swift`,
  `PersistenceKitBackendTests.swift`,
  `PersistenceKitBackendUnreadableExtensionsTests.swift`,
  `QueueClaimGateTests.swift`,
  `QueueKitTelemetryFailClosedTests.swift`,
  `QueueKitTelemetryThrottleTests.swift`, `ReclaimInFlightTests.swift`,
  `RefusedJobLogTests.swift`, `ReleaseJobsTests.swift`,
  `ReleaseTests.swift`,
  `SchemaLadderEndTests.swift`, `StreamScopedDrainTests.swift`,
  `SupportingTypeTests.swift`, `WatcherTests.swift`,
  `WireJSONScanTests.swift`, and `Fixtures/` (the shared byte-identity and
  decode vectors); `Package.swift`
- `Tests/Integration/QueueKitIntegrationTests/`: `FrontierEntriesTests.swift`

Depends on `SubstrateTypes` (HLC), `PersistenceKit` (Storage) and
`IntellectusLib` (telemetry); not ConvergenceKit (SPEC § 3, I-10).

**Rust:** `packages/kits/QueueKit/rust/` (crate `queuekit`; depends on
`substrate-types` and `intellectus-lib`, on `persistence-kit` optionally
under the `persistencekit` feature, and on `notify` optionally under the
`watch` feature, which is on by default)

- `src/lib.rs`: module declarations and the crate-root re-exports
- `src/error.rs`: `QueueError`
- `src/job.rs`: wire types: `Job`, `JobId`, `StreamId`, `SessionId`,
  `ToolName`, `HLC` (re-exported from substrate-types), `ObservationStatus`,
  `ArtifactRef`, `CodableValue`, `SignalFile`, and the encoding free functions
- `src/identifier.rs`: the identifier check (characters, the combined
  177-byte bound, the 176-byte stream bound) every backend's write and
  `acquire_drain_lease` run, crate-private (SPEC § 6); its two bounds,
  `MAX_CLAIM_IDENTIFIER_UTF8_BYTES` and `MAX_STREAM_ID_UTF8_BYTES`, are
  re-exported from the crate root
- `src/wire_read.rs`: crate-private; reads a job file's JSON as Swift does
  (first duplicate key, integer text, nesting bound), used by
  `job::decode_job`
- `src/refused_log.rs`: crate-private; the escaped `[QueueKit]` stderr lines
  both drains write for a job they refused (SPEC B-6), the Rust twin of
  Swift `RefusedJobLog`
- `src/backend.rs`: `QueueBackend` trait, `WatchHandler` type alias,
  `DEFAULT_CLAIM_BATCH_LIMIT`
- `src/backend/queue_claim_gate.rs`: the `QueueClaimGate` trait (SPEC B-11),
  re-exported from the crate root
- `src/backend/claim_gate_retry_interval.rs`: crate-private; the 200 ms
  re-ask interval of a refused watch pass
- `src/facade.rs`: `QueueKit<B>` facade (mirrors Swift's `QueueKit` class),
  `QueueLatencyWindow`, and the drain telemetry
- `src/facade/release.rs`: the facade's `release` (SPEC B-12)
- `src/filesystem/with_claim_gate.rs`,
  `src/persistencekit/with_claim_gate.rs`: each backend's `with_claim_gate`
- `src/filesystem/claim_if_open.rs`, `src/persistencekit/claim_if_open.rs`:
  crate-private; each backend's gated claim pass
- `src/filesystem/release_claimed.rs`, `src/filesystem/find_claimed_file.rs`:
  crate-private; Filesystem `release` and the `cur/` lookup it shares with
  `complete`
- `src/persistencekit/release_claimed.rs`,
  `src/persistencekit/return_claimed_to_new.rs`: crate-private;
  PersistenceKit `release` and the one `cur`-to-`new` update it shares with
  `release_jobs` and `reclaim_in_flight_for_stream`
- `src/drain_lease.rs`: `DrainLease`, `DRAIN_LEASE_TTL_SECS`,
  `DRAIN_LEASE_HEARTBEAT_SECS`, `wall_now_secs`, `holder_is_alive`
- `src/filesystem.rs`: `FilesystemBackend`
- `src/filesystem/frontier_entries.rs`: crate-private; the queue-directory
  listing every Filesystem reader of `cur/`, `claim/`, `new/` and `done/`
  shares: a missing directory is empty, any other listing or entry error is
  `BackendUnavailable` (SPEC section 6)
- `src/completion_clock.rs`: crate-private; `CompletionClock`, the locked
  `HLCGenerator` the Filesystem backend stamps completions with, the Rust
  twin of Swift `HLCBox` (R-295)
- `src/persistencekit.rs`: `PersistenceKitBackend`, `QueueKitSchema`,
  `QUEUE_KIT_TABLE_NAME` (behaviour-conformant, feature `persistencekit`)
- `src/checkpoint.rs`: `QueueCheckpointStore`, `QueueCheckpointWrite`,
  `CheckpointPrecondition`, `QueueCheckpointLease` (public, feature
  `persistencekit`)
- `tests/`: `await_drain.rs`, `await_drain_snapshot.rs`, `bounded_claim.rs`,
  `checkpoints.rs`, `conformance.rs`,
  `identifier_length_limit.rs`, `identifier_validation.rs`,
  `in_flight_count.rs`, `parity.rs`, `payload_decode_refusal.rs`,
  `reclaim_in_flight.rs`, `release_jobs.rs`, `stream_scoped.rs`,
  `watch_evented.rs`, `watch_polling.rs`; `Cargo.toml`
- `tests/integration/` (the `integration` test target, `tests/integration/main.rs`):
  `claim_gate.rs`, `frontier_entries.rs`, `release.rs`

**Python:** `packages/kits/QueueKit/python/` (package `queuekit`)

- `queuekit/queue.py` (`QueueKit`), `queuekit/filesystem_backend.py`
  (`FilesystemBackend`), `queuekit/errors.py` (`QueueError` and its
  subclasses, `DecodingFailed` included), `queuekit/job.py` (`Job`,
  `SignalFile`, `ObservationStatus`, `ArtifactRef`, `HLC`, encoding
  functions), `queuekit/advance_hlc.py` (the HLC successor rule, R-295),
  `queuekit/claim_gate.py` (`QueueClaimGate`, SPEC B-11, exported from the
  package root), `queuekit/claim_gate_retry_interval.py` (the 200 ms re-ask
  interval of a refused watch pass), `queuekit/claim_if_open.py` (the gated
  claim pass), `queuekit/release_claimed_job.py` (the backend's `release`,
  SPEC B-12), `queuekit/find_claimed_file.py` (the `cur/` lookup `complete`
  and `release` share), `queuekit/frontier_entries.py` (the queue-directory
  listing: a missing directory is empty, any other listing error raises
  `QueueError`, SPEC section 6),
  `queuekit/__init__.py` (package exports). The Python port is
  the third conformance leg: it implements the Filesystem backend **only**
  and must produce byte-identical files to Swift/Rust (SPEC § 7, C-7). It has
  no PersistenceKit backend by design.
- `tests/`: `test_claim_gate.py`, `test_conformance.py`,
  `test_filesystem_backend.py`, `test_payload_decode_refusal.py`,
  `test_release.py`; `pyproject.toml`
- `tests/integration/`: `test_frontier_entries.py`
- **Known divergence (2026-10-14).** `FilesystemBackend.drain_available()`
  claims each file with a single direct no-replace `new/<name>` →
  `cur/<name>` rename. `EEXIST` with `new/<name>` gone is a lost race and is
  skipped; with the source still present it is a collision and raises
  `RenameFailed`, leaving both files untouched. There is no `claim/` two-step
  claim required by SPEC I-3, no `limit`, no reclaim and no stream-scoped
  drain, and `queuekit/queue.py` has no pending, in-flight or outstanding
  counts. There is no `newest_submitted_at`. These are defects in the Python
  port; the contract above is unchanged (SPEC § 7).

## § 2: Public types

### `QueueKit` (Interface)

The public entry point; mounts one backend and delegates to it
(SPEC § 1, § 3).

**Swift:**

```swift
public final class QueueKit: Sendable {
    public let backend: any QueueBackend
    public let root: URL?
    /// Estate tag for queue.* telemetry metrics. Set at mount time by the
    /// composition layer (e.g. GeniusLocusKit) before any drain calls.
    nonisolated(unsafe) public var estateTag: String   // default "unknown"

    /// Mount the Filesystem backend at `root`: creates the five
    /// maildir subdirectories and sweeps stale tmp/ files (SPEC § 4 I-2, B-7).
    /// `claimGate` binds a claim gate to the Filesystem backend (SPEC B-11).
    public init(root: URL, hlcGenerator: HLCGenerator,
                claimGate: (any QueueClaimGate)? = nil) throws
    /// Mount an explicit backend (PersistenceKit / InMemory / tests).
    public init(backend: any QueueBackend, root: URL? = nil)

    // Maildir management (Filesystem)
    public static let maildirSubdirs: [String]    // ["tmp","new","cur","claim","done"]
    public static func ensureMaildir(root: URL) throws
    public static func cleanStaleTmpFiles(root: URL) throws
}

/// Files in tmp/ older than this on init are swept (SPEC § 5, B-7).
public let staleTmpThreshold: TimeInterval   // 5 * 60
```

**Rust:** `pub struct QueueKit<B: QueueBackend>` in `src/facade.rs`
(re-exported from `lib.rs` as `queuekit::QueueKit`). It mirrors the Swift
facade: same four permanent method names (`send`/`drain`/`watch`/`reply`),
same drain telemetry via IntellectusLib, and same `estate_tag` field. The
generic parameter `B` is required because the `watch` method carries a
generic handler through the `QueueKit` surface: the trait itself uses a
boxed `WatchHandler` to stay `dyn`-compatible, but the facade's `watch`
re-introduces the generic so callers do not need to box manually. For the
common case use `QueueKit<FilesystemBackend>`.

```rust
pub struct QueueKit<B: QueueBackend> {
    // fields private; accessed through methods below
}
impl<B: QueueBackend> QueueKit<B> {
    pub fn new(backend: B) -> Self
    /// Set the estate tag used in queue.* telemetry metrics. Mirrors Swift `estateTag`.
    pub fn set_estate_tag(&self, tag: &str)
    /// Access the underlying backend directly (for tests or advanced use).
    pub fn backend(&self) -> &B
}
```

### `QueueBackend` (protocol)

The contract every backend conforms to (SPEC § 4, I-9). Listed under
§ 3 with the four operations it carries.

### `QueueClaimGate` (protocol)

A caller-supplied predicate a backend asks before it claims (SPEC B-11).

**Swift:**

```swift
public protocol QueueClaimGate: Sendable {
    func mayClaim() async -> Bool
}
```

Bound by the optional `claimGate: (any QueueClaimGate)? = nil` parameter of
`PersistenceKitBackend.init(storage:claimGate:)`,
`FilesystemBackend.init(root:hlcGenerator:claimGate:)` and
`QueueKit.init(root:hlcGenerator:claimGate:)`; each backend keeps it as
`public let claimGate: (any QueueClaimGate)?`.

**Rust:**

```rust
pub trait QueueClaimGate: Send + Sync {
    fn may_claim(&self) -> bool;
}
```

Re-exported from the crate root as `queuekit::QueueClaimGate`. Bound by
`FilesystemBackend::with_claim_gate(self, gate: Arc<dyn QueueClaimGate>) -> Self`
and `PersistenceKitBackend::with_claim_gate(self, gate: Arc<dyn QueueClaimGate>) -> Self`.

**Python:** `queuekit.QueueClaimGate`, a `typing.Protocol` with
`may_claim() -> bool`. Bound by `claim_gate: QueueClaimGate | None = None` on
`FilesystemBackend(root, node_id=1, claim_gate=None)` and
`QueueKit(root, node_id=1, claim_gate=None)`.

**Behaviour (all ports).** With no gate bound, a drain claims as SPEC B-2. A
gated drain or watch pass asks the gate once, before any lock, transaction or
file move. When the gate answers no, the pass returns an empty result: every
job stays in `new`, nothing is written, and the facade's drain emits no drain
telemetry. A refused watch pass asks again every 200 ms, without waiting for a
wake. `awaitDrain` keeps waiting while the gate refuses, because the refused
jobs stay outstanding.

### `Job`

A queued unit of work; `payload` is opaque, `extensions` survives
verbatim (SPEC § 4, I-5, I-6).

**Swift:**

```swift
public struct Job: Sendable, Codable, Identifiable, Hashable {
    public let id: JobID
    public let streamID: StreamID
    public let submittedAt: HLC          // imported from SubstrateTypes
    public let priority: Int             // default 50; lower = higher priority
    public let payload: Data             // opaque; never inspected
    public var extensions: [String: CodableValue]   // preserved verbatim
    public init(id: JobID, streamID: StreamID, submittedAt: HLC,
                priority: Int = 50, payload: Data,
                extensions: [String: CodableValue] = [:])
}
```

**Rust:**

```rust
// HLC is consumed from substrate-types (`substrate_types::hlc::HLC`);
// re-exported as `queuekit::HLC` for ergonomic call-site use.
pub struct Job {
    pub id: JobId,
    pub stream_id: StreamId,
    pub submitted_at: HLC,
    pub priority: i64,          // 64-bit, as Swift's Int
    pub payload: Vec<u8>,
    pub extensions: Map<String, CodableValue>,
}
```

### Identifier types: `JobID`, `StreamID`, `SessionID`, `ToolName`

String-wrapping value types (SPEC § 4). `JobID.generate()` mints a
UUID as 32 lowercase hex chars (no hyphens); `SessionID.mint()` is
minted by the backend at claim time. Session granularity is
backend-specific: the **PersistenceKit** backend mints ONE session per
`drainAvailable(limit:)` pass, every job claimed in that pass shares it as a
claim-group handle, which `completeSession(_:status:)` retires in one
update (SPEC I-3 / B-4a). The **Filesystem** backend mints one session
per claimed file (its claim is a per-file two-step rename through
`claim/`, SPEC I-3, with no batch group), and offers no
`completeSession`. A job's `StreamID` and `JobID` together are at most 177
UTF-8 bytes (`QueueIdentifier.maxClaimIdentifierUTF8Bytes`; Rust and Python
`MAX_CLAIM_IDENTIFIER_UTF8_BYTES`), and neither may be empty, `.`, `..`, or
contain `/`, `\` or a control character. Every backend, Filesystem and
PersistenceKit alike, enforces this at `write` and `writeBatch` before any
storage mutation, and `QueueCheckpointStore.acquireDrainLease`, which has
only a stream, refuses one longer than 176 UTF-8 bytes
(`QueueIdentifier.maxStreamIDUTF8Bytes`; Rust and Python
`MAX_STREAM_ID_UTF8_BYTES`), the combined bound less the one byte of the
shortest job id; each throws `invalidIdentifier` (SPEC § 6). The bound is
what the longest name the Filesystem backend builds leaves for the two ids:
the claim name `<32-hex token>-<HLC>-<stream>-<job id>` is 33 + H + 1 + S +
1 + J, H is at most 43 at the widest HLC its field types allow, and NAME_MAX
is 255 (UTF-16 code units on APFS, bytes on ext4; a UTF-8 byte count is
never below the UTF-16 unit count, so it bounds both): 255 - 33 - 43 - 2 =
177. The lease temp name `.<stream>.drain.lease.tmp.pid-<pid>-<UUID>` is at
most S + 69, 245 at the stream bound. So every job that is written can be
drained, and a stream that is accepted can hold its drain lease (R-66). The
PersistenceKit backend builds no file name from an id and enforces the same
bound, so a job is valid on every backend or on none;
`ToolName` names a tool for allowlist validation (SPEC § 2).

**Swift:**

```swift
public struct JobID: Sendable, Hashable, Codable, RawRepresentable {
    public let rawValue: String
    public init(rawValue: String)
    public static func generate() -> JobID    // 32 hex chars, no hyphens
}
public struct StreamID: Sendable, Hashable, Codable, RawRepresentable {
    public let rawValue: String
    public init(rawValue: String)
}
public enum QueueIdentifier {
    public static let maxClaimIdentifierUTF8Bytes = 177   // stream + job id, enforced at write (SPEC § 6)
    public static let maxStreamIDUTF8Bytes = 176          // enforced at acquireDrainLease (SPEC § 6)
}
public struct SessionID: Sendable, Hashable, Codable, RawRepresentable {
    public let rawValue: String
    public init(rawValue: String)
    public static func mint() -> SessionID
}
public struct ToolName: Sendable, Hashable, Codable, RawRepresentable {
    public let rawValue: String
    public init(rawValue: String)
}
```

**Rust:** `pub struct JobId(pub String);`, `pub struct StreamId(pub String);`,
`pub struct SessionId(pub String);`, `pub struct ToolName(pub String);`.
`queuekit::MAX_CLAIM_IDENTIFIER_UTF8_BYTES` (`usize`, 177) is the combined
write bound and `queuekit::MAX_STREAM_ID_UTF8_BYTES` (`usize`, 176) the
lease's stream bound. Python exports `MAX_CLAIM_IDENTIFIER_UTF8_BYTES` (177)
and `MAX_STREAM_ID_UTF8_BYTES` (176) from the package root. The
Rust `ToolName` exposes `new(impl Into<String>)`, `raw_value() -> &str`, and
`validate(&self, allowlist: &[ToolName]) -> Result<(), QueueError>` (yields
`QueueError::UnknownTool` on mismatch). `SessionId` is minted by the backend
at claim time.

### `ObservationStatus`

The job outcome; raw values match the signal-file `status` field
exactly (SPEC § 4, I-7).

**Swift:**

```swift
public enum ObservationStatus: String, Sendable, Codable {
    case running          = "running"
    case done             = "done"
    case doneWithConcerns = "done_with_concerns"
    case needsContext     = "needs_context"
    case blocked          = "blocked"
    public var isTerminal: Bool    // false only for .running
}
```

**Rust:**

```rust
pub enum ObservationStatus { Running, Done, DoneWithConcerns, NeedsContext, Blocked }
impl ObservationStatus {
    pub fn raw(&self) -> &'static str;            // matches Swift rawValue
    pub fn from_raw(s: &str) -> Option<Self>;
    pub fn is_terminal(&self) -> bool;
}
```

### `ArtifactRef`

A typed reference recorded in a reply (SPEC § 5, B-4). Serialized as
`{"type": "...", "value": "..."}`.

**Swift:**

```swift
public enum ArtifactRef: Sendable, Hashable, Codable {
    case filePath(String)          // "file_path"
    case commitHash(String)        // "commit_hash"
    case signalFile(String)        // "signal_file"
    case trajectoryStepID(String)  // "trajectory_step_id"
}
```

**Rust:**

```rust
pub enum ArtifactRef { FilePath(String), CommitHash(String),
                       SignalFile(String), TrajectoryStepId(String) }
impl ArtifactRef { pub fn type_tag(&self) -> &'static str; pub fn value(&self) -> &str; }
```

### `CodableValue`

The recursive value type carried in `Job.extensions`; round-trips
verbatim (SPEC § 4, I-6).

**Swift:**

```swift
public indirect enum CodableValue: Sendable, Codable, Hashable {
    case null
    case bool(Bool)
    case int(Int64)
    case double(Double)
    case string(String)
    case array([CodableValue])
    case object([String: CodableValue])
}
```

**Rust:** `pub type CodableValue = serde_json::Value;` (Python: native
`dict`/`list`/scalars).

**Numbers:** decoded through `WireFormat.decoder`, a number is `.int` only when
it was written as an integer that fits Int64; written with a fraction or an
exponent (`1.0`, `1e-400`) it is `.double`, as Rust's `serde_json::Value` and
Python's `float` hold it (SPEC C-9). A plain `JSONDecoder` carries no number
text, and through one a number reads as `.int` whenever Int64 decodes it.

**Decode bound, all ports:** a value at a coding path longer than 100 (array
indices counting) is refused: Swift `CodableValue.init(from:)` throws
`DecodingError.dataCorrupted` (internal `CodableValue.maxCodingPathLength`),
Rust `decode_job` and Python `decode_job` refuse the job file (SPEC I-6).

### `SignalFile`

The durable terminal observation written by `reply()` before a job
reaches `done` (SPEC § 5, B-4).

**Swift:**

```swift
public struct SignalFile: Sendable, Codable {
    public let jobID: JobID
    public let status: ObservationStatus
    public let artifacts: [ArtifactRef]
    public let completedAt: HLC
    public init(jobID: JobID, status: ObservationStatus,
                artifacts: [ArtifactRef], completedAt: HLC)
}
```

**Rust:**

```rust
pub struct SignalFile {
    pub job_id: JobId, pub status: ObservationStatus,
    pub artifacts: Vec<ArtifactRef>, pub completed_at: HLC,
}
```

### `WireFormat`

The canonical encoder/decoder and filename builder shared by all ports
for byte-identity (SPEC § 7, C-7).

**Swift:**

```swift
public enum WireFormat {
    public static func filename(for job: Job) -> String
    public static func sortableHLC(_ hlc: HLC) -> String   // 016d-08d-010u, causal-sortable
    public static let encoder: JSONEncoder   // .sortedKeys, .withoutEscapingSlashes
    public static let decoder: JSONDecoder   // strict: see below
}
```

`decoder` runs a strict pre-scan before decoding (SPEC C-9): a trailing comma,
a byte-order mark, UTF-16 or UTF-32 input, any other form that is not
strict JSON in UTF-8, or an object holding two keys equal under Unicode NFC
but written differently throws `DecodingError.dataCorrupted`, whose
description names a byte offset and never the file's text.

**Rust:** free functions on the crate root, `filename_for_job(&Job) -> String`,
`sortable_hlc(&HLC) -> String`, `encode_job(&Job) -> Vec<u8>`,
`encode_signal(&SignalFile) -> Vec<u8>`, `decode_job(&[u8]) -> Result<Job, serde_json::Error>`,
`base64url_encode(&[u8]) -> String`, `base64url_decode(&str) -> Option<Vec<u8>>`.
Rust has no signal decoder. Python exports `decode_signal(bytes) -> SignalFile`
beside `encode_signal`; it reads as Swift `SignalFile.init(from:)` does (typed
fields at their ranges, a known `status`, a known artifact `type`) and raises
`DecodingFailed` for any file that does not decode.

**Payload decode, all ports:** Swift `Job.base64urlDecode(_:) -> Data?`, Rust
`base64url_decode` (above) and Python `base64url_decode(str) -> bytes` decode
one rule (SPEC I-6): `nil` / `None` / `DecodingFailed` for any string outside
it, never an empty payload. The job decode refuses such a payload: Swift
`Job.init(from:)` throws `DecodingError.dataCorrupted` on the `payload` key,
Rust `decode_job` returns `serde_json::Error` (`DecodingFailed` through
`From`), and Python `decode_job` raises `DecodingFailed`, which it raises for any file
that does not decode: bad JSON, a missing field, a field of the wrong JSON
type or out of its range (read as Swift reads it: `id` and `stream_id`
strings, `priority` an Int64, `physical_time` an Int64, `logical_count` an
Int32, `node_id` a UInt32; a bool or a numeric string is refused; a number
written with a fraction or exponent is read exactly from its decimal text,
never through a double, at any magnitude when integral, so 1.0, 1e2 and 1.5e1
read and 1.5 is refused; an exponent of magnitude above 127 is refused; a
value out of range is refused, never truncated; Rust `decode_job` reads by
the same rule; neither ever reads a different value than Swift, though both
refuse some forms Swift reads, pinned by
`Tests/QueueKitTests/Fixtures/integer_field_number_forms.tsv`),
and missing or non-object `extensions`. Pinned by
`Tests/QueueKitTests/Fixtures/payload_base64url_cases.tsv` (SPEC C-8).

**JSON forms, all ports (SPEC C-9):** the first of duplicate keys wins;
two keys of one object equal under Unicode NFC but written differently
refuse the file, in any object; NaN and Infinity are refused; an extensions
number written `-0` reads as the integer 0; an extensions integer beyond
Int64 reads as a Double and one beyond a Double's range is refused; a lone
surrogate in a string or key that is read is refused; a file nested deeper
than 512 is refused. Every port reads the file as strict JSON in strict
UTF-8 (a trailing comma, a byte-order mark or UTF-16 is refused). Rust
`PersistenceKitBackend::decode_row` reads stored extensions text by the same
rules as Swift `decodeRow`. Pinned by
`Tests/QueueKitTests/Fixtures/json_forms.tsv`.

**Refused-job log (SPEC B-6, ruling R-68; K-556 widening per recorded ruling):** a
Filesystem drain that retires a refused job file writes one line naming the
file, never its content: `retired refused job file to done/: <name>`. Every
failed no-replace move to `done/` instead writes one line unless it returns
`ENOENT` and the refused source is gone:

- `EEXIST`: `refused job file not retired: done/ already holds <name>`.
- Any other errno N: `refused job file not retired: move to done/ failed (errno N) for <name>`,
  where N is the decimal platform errno.
- No errno (Rust and Python): `refused job file not retired: move to done/ failed (no errno) for <name>`.
  Swift renames always supply an errno.

`ENOENT` is silent only when the refused source is gone. With the source
present (for example, `done/` is missing), it logs the errno-2 line.
Every failure is non-throwing, leaves any still-present refused file in
place (`cur/` after an all-streams claim or `new/` on a stream-scoped drain),
preserves an existing `done/` occupant and continues the drain. A stream-scoped drain
(Swift and Rust) retries the file in `new/` and repeats a logged failure
line once per drain pass that retries it, without remembering
logged names; an all-streams drain logs once and leaves the file in `cur/`
until reclaim.
A PersistenceKit drain writes one line naming the job id of a refused row it
retires, and a report when the retire matched no row. Names and ids are
escaped by one rule in every port, so a crafted name cannot forge a line.
Swift writes through OSLog (internal `RefusedJobLog`, failure via
`RefusedJobLog.write(notRetired:errno:)`, text from
`RefusedJobLog.line(notRetired:errno:)`, errno `Int32`, subsystem
`com.mootx01.kit`, category `QueueKit`; public, error level, fault for a row
retire that matched no row; a task-local `tap` for tests). Rust writes the
same text to stderr as `[QueueKit] <line>` (internal `refused_log`, failure
text from `refused_log::refused_not_retired_line`, errno `Option<i32>`, std
only; a `#[cfg(test)]` thread-local capture for the crate's tests). Python,
which has only the all-streams Filesystem drain, writes through the
`queuekit` logger at error level (failure via
`_log_refused_job_not_retired(name: str, err: int | None)`).

### `MissionContext`

An optional caller-side payload type encoded into `Job.payload`;
QueueKit treats it as opaque bytes (SPEC § 4, I-5). It is one example
of a caller-domain payload struct: general callers define their own
payload type instead.

**Swift:**

```swift
public struct MissionContext: Sendable, Codable, Hashable {
    public let missionPath: String
    public let worktree: String
    public let branch: String
    public let autonomyProfile: String
    public let riskClass: String
    public let baseCommit: String
    public let priorTrajectoryID: String?
    public let inheritedSkills: [String]
    public init(missionPath: String, worktree: String, branch: String,
                autonomyProfile: String, riskClass: String, baseCommit: String,
                priorTrajectoryID: String? = nil, inheritedSkills: [String] = [])
}
```

(No Rust/Python equivalent; it is a caller-domain convenience.)

### `DrainLease`

A stream-keyed heartbeat-TTL drain lease (SPEC I-3, T2).
Guarantees exactly one drainer per `(estate, stream)` pair. Each stream has an
independent lease file (`<dir>/<stream>.drain.lease`), so two streams can be
held concurrently. `<stream>` is the stream sanitised in all three ports: each
Unicode scalar that is an ASCII letter or digit, `_` or `-` is kept, and every
other scalar becomes one `_` (SPEC § 6, Invalid identifier). The owner token in
the temp name is sanitised the same way. TTL 15 s; heartbeat cadence 5 s; write-then-re-read race
resolution; atomic temp+rename write. Filesystem form only (Postgres-estate
DB-backed lease is deferred).

**Swift:**

```swift
public struct DrainLease: Sendable {
    public let leaseURL: URL
    public let owner: String       // "pid-<PID>-<instanceToken>"
    public let ttl: TimeInterval
    public static let heartbeatInterval: TimeInterval   // 5 s
    public static let defaultTTL: TimeInterval          // 15 s

    public init(directory: URL, stream: String, instanceToken: String,
                ttl: TimeInterval = DrainLease.defaultTTL)

    /// Acquire iff absent, ours, expired, or held by a dead process.
    /// Returns true iff this drainer holds it.
    public func tryAcquire(now: Date) -> Bool
    /// Refresh the heartbeat while holding the lease.
    public func heartbeat(now: Date)
    /// True iff another, live drainer holds a fresh (non-expired) lease.
    public func isHeldByOther(now: Date) -> Bool
    /// Release on clean teardown (removes the lease file immediately).
    public func release()
}
```

**Rust:** `pub struct DrainLease` in `src/drain_lease.rs`; re-exported from
`lib.rs`. Methods: `new(dir, stream, owner)`, `with_ttl(dir, stream, owner, ttl)`,
`try_acquire(now_secs: f64) -> bool`, `heartbeat(now_secs: f64)`,
`is_held_by_other(now_secs: f64) -> bool`, `release()`. Constants:
`DRAIN_LEASE_TTL_SECS: f64 = 15.0`, `DRAIN_LEASE_HEARTBEAT_SECS: f64 = 5.0`,
`wall_now_secs() -> f64` (wall-clock helper for the heartbeat loop). The
liveness probe is public in Rust, `pub fn holder_is_alive(owner: &str) -> bool`
(module `drain_lease`, not re-exported at the crate root); its Swift twin
`DrainLease.holderIsAlive(_:)` is an internal static.

**Reclaim rule (both ports).** `tryAcquire` / `try_acquire` stands down only
when the lease file names another owner, its heartbeat is within the TTL, AND
that owner counts as alive. Otherwise it attempts to write its own heartbeat
and re-reads the file, holding the lease iff the re-read names it (last writer
wins). A holder counted as dead makes its lease eligible for takeover without
waiting for the TTL. Liveness is read from `pid-<pid>-<token>`: both ports
parse the pid as a 32-bit signed integer. Swift asks `kill(pid, 0)`; Rust reads
`/proc/<pid>` on Linux, calls `kill(pid, 0)` directly on other Unix targets,
and counts every holder alive on non-Unix targets. A `kill` result of success
or EPERM counts as alive; other failures count as dead. On Linux, Rust counts
a missing or inaccessible `/proc/<pid>` path as dead. An owner with no pid or
one that does not parse in range (including one above 2147483647) counts as
alive. `isHeldByOther` / `is_held_by_other` applies the same three conditions.
Each acquire also first removes temp files beside the lease whose owner is not
this drainer and counts as dead (`.<stream>.drain.lease.tmp.<owner>`), and
removes every legacy
`<stream>.drain.lease.sb-*` temp regardless of whether its writer is alive:
no build of either port writes that form any more, so none is ever read.

### `QueueLatencyWindow` and `QueueLatencyWindowBox`

Two related types that feed the `reportQueueStats` telemetry function (§ 3).
`QueueLatencyWindow` accumulates raw drain-latency samples for percentile
computation; `QueueLatencyWindowBox` wraps it in a `Mutex` so concurrent
drain calls on the same `QueueKit` instance share one box per estate stream
without corrupting the sample array.

**Swift:**

```swift
/// Rolling window of drain-latency samples. NOT synchronised itself —
/// access goes through QueueLatencyWindowBox.
public struct QueueLatencyWindow: Sendable {
    public init(capacity: Int = 100)
    /// Append a sample (ms), evicting the oldest when over capacity.
    public mutating func append(_ ms: Double)
    /// p-th percentile (0–100) of the current window.
    /// Returns 0 when empty or when `p` is out-of-range / non-finite.
    public func percentile(_ p: Double) -> Double
}

/// Thread-safe holder combining the latency window and emission throttle
/// under a single Mutex. The combined lock makes sample-and-check-throttle
/// one atomic operation, preventing a concurrent drain from racing between
/// shouldEmit == true and the subsequent gate update.
public final class QueueLatencyWindowBox: Sendable {
    public init(capacity: Int = 100)

    /// Append a latency sample and check the emission throttle atomically.
    ///
    /// The sample is ALWAYS appended so the rolling window accumulates every
    /// drain tick — aggregate p50/p95 reflects all ticks, not only the ones
    /// that fire an emission.
    ///
    /// - Parameters:
    ///   - ms: Drain latency in milliseconds.
    ///   - now: Caller-supplied epoch-seconds (never calls Date() internally).
    ///   - interval: Minimum seconds between Intellectus.report emissions.
    /// - Returns: `(p50, p95, shouldEmit)` — percentiles from the current
    ///   window plus a flag that is `true` at most once per `interval`.
    ///   When `shouldEmit` is `true`, `lastEmissionEpoch` is updated inside
    ///   the lock.
    public func sample(_ ms: Double, now: Double, interval: Double)
        -> (p50: Double, p95: Double, shouldEmit: Bool)
}
```

**Rust:** `QueueLatencyWindow` is `pub` in `src/facade.rs` (re-exported from
`lib.rs`). The Rust `QueueKit<B>` facade holds it as `Mutex<QueueLatencyWindow>`
directly: there is no separate `QueueLatencyWindowBox` type; thread safety is
internal to the facade. The `QueueLatencyWindowBox` is a **Swift-only** public
type (see § 7). Callers do not interact with either type directly on the Rust
side; telemetry is emitted inline by the Rust `drain` / `drain_for_stream`
methods.

### Backends: `FilesystemBackend`, `PersistenceKitBackend`

The two concrete backends (plus InMemory, which is
`PersistenceKitBackend` over in-memory `Storage`) (SPEC § 1, § 4, I-9).

**Swift:**

```swift
public final class FilesystemBackend: QueueBackend, @unchecked Sendable {
    public let root: URL
    public let claimGate: (any QueueClaimGate)?
    public init(root: URL, hlcGenerator: HLCGenerator,
                claimGate: (any QueueClaimGate)? = nil) throws
    /// Return the claimed job back to new/ (SPEC B-12); the session is not checked.
    public func release(_ jobID: JobID, session: SessionID) async throws
    /// Purge at most `limit` signalled done jobs by submit HLC, oldest first,
    /// leaving unreadable and unsignalled files and orphan signals intact (B-10).
    public func purgeCompleted(stream: StreamID, submittedBefore cutoff: Date, limit: Int) async throws -> Int
    // All-streams reclaim: moves the claimed files in "claim/", then every "cur/" file,
    // back to "new/" and returns the count moved. Not stream-scoped (maildir has
    // one shared cur/). Takes no DrainLease; QueueKit never calls it: the caller
    // that mounts the backend runs it to recover orphaned in-flight jobs.
    // A missing cur/ or claim/ reads as empty: the call reclaims nothing and
    // returns 0. Any other listing failure throws backendUnavailable /
    // BackendUnavailable. The claim/ sweep runs first, so a failure in cur/
    // leaves the claim/ jobs already moved back to new/ (SPEC section 6).
    @discardableResult
    public func reclaimInFlight() async throws -> Int
}

public let queueKitTableName: String   // "queuekit_jobs"
public enum QueueKitSchema {
    public static let kitID: String
    public static let version: Int
    public static func declaration() -> SchemaDeclaration   // mutable table; never appendOnly
}
public final class PersistenceKitBackend: QueueBackend, @unchecked Sendable {
    public let storage: any Storage
    public let claimGate: (any QueueClaimGate)?
    // Mounts on `storage` and opens nothing: the QueueKit declaration must already
    // be registered on this same instance (SPEC B-9), by openSchema(on:) (create)
    // or storage.openExisting(schema: QueueKitSchema.declaration()) (attach).
    // `claimGate` binds a claim gate (SPEC B-11).
    public init(storage: any Storage, claimGate: (any QueueClaimGate)? = nil)
    /// Return the job `session` holds back to "new" (SPEC B-12).
    public func release(_ jobID: JobID, session: SessionID) async throws
    /// Purge at most `limit` done rows by submit HLC in one serializable
    /// transaction; refused done/blocked rows qualify, checkpoint rows do not.
    public func purgeCompleted(stream: StreamID, submittedBefore cutoff: Date, limit: Int) async throws -> Int
    // Create form of SPEC B-9: storage.open(schema: QueueKitSchema.declaration()),
    // declaring the table on this instance only. A storage failure throws
    // QueueError.backendUnavailable.
    public static func openSchema(on storage: any Storage) async throws
    // Inherent (not on QueueBackend): single-pass batch completion — retire every
    // cur job of one batch session in one update. SPEC B-4a. Interface: reply(session:).
    @discardableResult
    public func completeSession(_ session: SessionID, status: ObservationStatus) async throws -> Int
    // Stream-scoped reclaim: resets every "cur" row for stream back to "new".
    // Called via QueueKit.reclaimInFlight(stream:). Gate: DrainLease.tryAcquire
    // must have succeeded for stream before this is called.
    @discardableResult
    public func reclaimInFlight(stream: StreamID) async throws -> Int
    // Every "new" plus "cur" job of the stream, each listed once even while claims
    // and releases run: the "new" jobs first, then the "cur" jobs, each block in
    // claim order (physical time, logical count, node id). Non-claiming.
    // A producer reads it once to see which items already have a job before it
    // enqueues. Called via QueueKit.liveJobs(stream:).
    public func liveJobs(stream: StreamID) async throws -> [Job]
    // Drainer's "not now" reply: returns the NAMED "cur" jobs to "new" (clearing
    // session_id) so the next drain(stream:) re-claims them. Moves only ids still
    // in "cur"; "done" rows are never touched, so a repeat call is a no-op. Needs
    // no lease proof (it names its jobs). Called via QueueKit.releaseJobs(_:).
    @discardableResult
    public func releaseJobs(_ ids: [JobID]) async throws -> Int
}
```

**Rust:**

```rust
pub struct FilesystemBackend { /* ... */ }
impl FilesystemBackend {
    // Same as with_hlc_generator(root, HLCGenerator::new(node_id)).
    pub fn new(root: impl Into<PathBuf>, node_id: i32) -> Result<Self, QueueError>;
    // Twin of Swift's init(root:hlcGenerator:): completion stamps come from `generator`.
    pub fn with_hlc_generator(root: impl Into<PathBuf>, generator: HLCGenerator) -> Result<Self, QueueError>;
    // Binds a claim gate (SPEC B-11).
    pub fn with_claim_gate(self, gate: Arc<dyn QueueClaimGate>) -> Self;
    // Twin of Swift's reclaimInFlight(): moves the claimed files in claim/, then every cur/
    // file, back to new/ and returns the count moved; takes no DrainLease.
    // A missing cur/ or claim/ reads as empty: the call reclaims nothing and
    // returns Ok(0). Any other listing or entry error returns BackendUnavailable.
    // The claim/ sweep runs first, so a failure in cur/ leaves the claim/ jobs
    // already moved back to new/ (SPEC section 6).
    pub fn reclaim_in_flight(&self) -> Result<usize, QueueError>;
}
// feature = "persistencekit": pub struct PersistenceKitBackend; (behaviour-conformant)
impl PersistenceKitBackend {
    // Mounts on `storage` and opens nothing: the QueueKit declaration must already
    // be registered on this same instance (SPEC B-9), by open_schema (create) or
    // storage.open_existing(&QueueKitSchema::declaration()) (attach).
    pub fn new(storage: Arc<dyn Storage>) -> Self;
    // Binds a claim gate (SPEC B-11).
    pub fn with_claim_gate(self, gate: Arc<dyn QueueClaimGate>) -> Self;
    // Create form of SPEC B-9: storage.open(&QueueKitSchema::declaration()),
    // declaring the table on this instance only. A storage failure returns
    // QueueError::BackendUnavailable.
    pub fn open_schema(storage: &dyn Storage) -> Result<(), QueueError>;
    // Inherent single-pass batch completion (SPEC B-4a) — O(N), not N×O(N).
    pub fn complete_session(&self, session: &SessionId, status: ObservationStatus)
        -> Result<usize, QueueError>;
}
```

**Purge overrides (SPEC B-10).** Both backends override the Swift protocol
requirement and the Rust trait method `fn purge_completed(&self, stream:
&StreamId, submitted_before_ms: i64, limit: usize) -> Result<usize, QueueError>`.
Python's Filesystem backend carries the same operation. PersistenceKit projects
only ids in one serializable transaction, with exact `status = "done"`, stream
equality and `physical_time < cutoff`, ordered by physical time, logical count,
node id and bounded by the limit. It deletes the selected ids with the same
status and stream fences, using chunked `IN` deletes; refused done/blocked rows
qualify without decoding, while checkpoints never qualify. Filesystem lists
`done/`, decodes job files, checks the stored job id as `complete` does, and
requires the corresponding signal. Candidates are ordered by submit HLC, then
filename. Unreadable or unsignalled files and orphan signals stay. Each job is
unlinked before its signal so a crash leaves only an inert signal, not an
unpurgeable unsignalled job; a job lost to concurrent `ENOENT` is not counted,
and signal `ENOENT` is ignored. After any removal, `done/` is fsynced once,
best-effort, including on a later unlink failure.

Swift storage failures (PersistenceKit) and listing failures (Filesystem) throw
`QueueError.backendUnavailable(detail:)`; Filesystem unlink failures throw
`QueueError.writeFailed(underlying:)` carrying a POSIX `NSError`. Rust returns
`QueueError::BackendUnavailable` / `QueueError::WriteFailed` for the same
failures. Python raises `QueueError` for listing failures and `WriteFailed`
for unlink failures. A missing `done/` returns zero in every Filesystem port;
nonpositive limits touch nothing (Rust permits only a zero unsigned limit).

**Opening contract (SPEC B-9).** Before the first read or write on a
`Storage` instance, register the QueueKit declaration on that instance:
create with `PersistenceKitBackend.openSchema(on:)` /
`PersistenceKitBackend::open_schema`, or attach to a table another opener
created with `storage.openExisting(schema: QueueKitSchema.declaration())` /
`storage.open_existing(&QueueKitSchema::declaration())`. Declarations are per
instance: opening on one instance (one SQLite connection, say) does not
declare the table on another instance over the same file. `QueueCheckpointStore`
uses its queue's backend storage and inherits the requirement. Mounting opens
nothing and is not refused; the first row operation (a read or write of
`queuekit_jobs`) on an undeclared instance is, and a call that reaches no row
(a zero-limit `drainAvailable`, an empty batch, no ids) returns its empty
result without asking the storage. A refused row operation, like any other
failure the storage raises, surfaces as `QueueError`: `writeFailed` /
`WriteFailed` from `write` and `writeBatch` (Rust `write`, `write_batch`),
`backendUnavailable` / `BackendUnavailable` from every other backend operation,
`openSchema` / `open_schema` and every checkpoint-store operation; never as an
empty queue, a zero count, nil/None or a raw `StorageError` (SPEC § 6). Errors
from caller code are not remapped: a `watch` handler's error ends the watch as
the handler produced it, in both ports, and in Rust a failed observer
subscription in `watch` is `WatcherFailed`.

## § 3: Public functions

### The four operations + inspection reads and purge (`QueueKit` Interface)

Behavioral contracts: SPEC § 5, B-1…B-5 and B-10.

**Swift:**

```swift
extension QueueKit {
    public func send(_ job: Job) async throws                       // SPEC B-1
    /// Bulk twin of `send`: enqueues all jobs and fsyncs `new/` ONCE. Returns
    /// the count written. FilesystemBackend overrides for a single durability
    /// barrier; the default loops `send`. Rust twin: `QueueKit::send_batch`.
    @discardableResult
    public func send(batch jobs: [Job]) async throws -> Int
    public func drain(limit: Int) async throws -> [(job: Job, sessionID: SessionID)]   // SPEC B-2 (all streams), at most `limit` jobs, oldest first
    public func drain(stream: StreamID, limit: Int) async throws -> [(job: Job, sessionID: SessionID)]  // stream-scoped drain contract: stream-scoped claim
    public func watch(handler: @escaping @Sendable (Job, SessionID) async throws -> Void) async throws  // SPEC B-3
    // watch() (FilesystemBackend + PersistenceKitBackend, both ports): drains
    // pre-existing jobs FIRST (before awaiting events), then on each wake drains
    // UNTIL EMPTY — not once per event. Draining-until-empty is load-robust: under
    // a burst the observer may coalesce inserts (fewer events than rows) or a wake
    // may be dropped while a serializable claim contends with concurrent inserts;
    // a once-per-event drain would strand the rows whose wake was coalesced away.
    // Fail-closed (SPEC B-3): a drain/claim error or a handler error is not
    // swallowed. The first one ends watch(), which rethrows it (Rust: returns
    // Err), on every path: Filesystem kqueue, inotify and poll (Swift), notify
    // and poll_watch_loop (Rust), and PersistenceKit in both ports.
    // Cancellation ruling: a CancellationError that reaches any Swift
    // `QueueBackend.watch` (`FilesystemBackend.watch` and
    // `PersistenceKitBackend.watch`) while its Task is cancelled is a normal return.
    // Every other error propagates, including a CancellationError raised while
    // the Task is not cancelled.
    public func reply(to jobID: JobID, status: ObservationStatus, artifacts: [ArtifactRef]) async throws // SPEC B-4
    @discardableResult
    public func reply(session: SessionID, status: ObservationStatus) async throws -> Int  // SPEC B-4a (single-pass batch completion)
    /// Batch twin of `reply(to:status:artifacts:)`: retires a list of jobs by id
    /// in one pass. FilesystemBackend overrides with one `cur/` scan and a single
    /// batched durability barrier. Returns the count completed. Filesystem skips
    /// an id with no confirmed file in `cur/` (including one already retired
    /// earlier in the batch) and does not count it, so a repeated id completes
    /// once. The default loop (PersistenceKit, InMemory) throws `jobNotFound` on
    /// the first missing or repeated id, after completing the entries before it.
    /// Used by corpus drain workers on backends without a session fast path.
    /// Rust twin: `QueueKit::reply_batch`.
    @discardableResult
    public func reply(batch completions: [(jobID: JobID, status: ObservationStatus)]) async throws -> Int
    public func inFlight() async throws -> [Job]                    // SPEC B-5
    public func pendingCount() async throws -> Int                  // depth probe (pending frontier: new/ plus claim/ on the Filesystem backend, all streams)
    public func pendingCount(stream: StreamID) async throws -> Int  // stream-scoped drain contract: per-stream depth probe
    public func inFlightCount() async throws -> Int                 // SPEC B-5 — in-flight count, no job rows read
    public func inFlightCount(stream: StreamID) async throws -> Int // SPEC B-5 — per-stream in-flight count, no job rows read
    public func outstandingCount() async throws -> Int              // SPEC B-5 — pending + in-flight, one snapshot
    public func outstandingCount(stream: StreamID) async throws -> Int // SPEC B-5 — per-stream pending + in-flight, one snapshot
    public func completed(streamID: StreamID? = nil) async throws -> [Job]   // SPEC B-5
    /// Bound retained receipts by removing at most `limit` done jobs of `stream`
    /// submitted before `cutoff`, oldest submit HLC first. Forwards to the backend.
    public func purgeCompleted(stream: StreamID, submittedBefore cutoff: Date, limit: Int) async throws -> Int  // SPEC B-10
    public func awaitDrain(pollInterval: Duration = .milliseconds(20),
                           timeout: Duration = .seconds(30)) async throws    // await-empty latch
    public func awaitDrain(stream: StreamID,
                           pollInterval: Duration = .milliseconds(20),
                           timeout: Duration = .seconds(30)) async throws    // stream-scoped twin
    /// Reset every in-flight ("cur") job for `stream` back to "new" so
    /// the next drain(stream:) re-claims them. Returns the count reclaimed.
    /// Gate: call ONLY immediately after DrainLease.tryAcquire succeeds for
    /// `stream`. The lease guarantees no other live drainer holds a fresh lease
    /// on `stream`; any "cur" job then belongs to a drainer that is gone or
    /// stale, or to this drainer (own-lease re-acquire). Delegates to
    /// PersistenceKitBackend.reclaimInFlight(stream:); returns 0 on other backends.
    /// Rust twin: `QueueKit::reclaim_in_flight_for_stream`.
    @discardableResult
    public func reclaimInFlight(stream: StreamID) async throws -> Int
    /// Every pending ("new") and claimed ("cur") job of `stream`: the jobs that
    /// still owe work. Non-claiming. Delegates to
    /// PersistenceKitBackend.liveJobs(stream:); returns an empty list on other
    /// backends. That empty list means the backend keeps no stream frontier to
    /// list, never that nothing is owed: a caller that reads owed work through
    /// this method mounts PersistenceKitBackend (ADR 0312).
    /// Rust twin: `QueueKit::live_jobs`.
    public func liveJobs(stream: StreamID) async throws -> [Job]
    /// Return the named claimed jobs to the pending frontier so a later drain
    /// claims them again: the drainer's "not now" reply for work it could not
    /// attempt for a transient reason (a busy store). Only jobs still in flight
    /// move; completed jobs are untouched. Returns the number moved. Delegates
    /// to PersistenceKitBackend.releaseJobs(_:); returns 0 on other backends.
    /// Rust twin: `QueueKit::release_jobs`.
    @discardableResult
    public func releaseJobs(_ ids: [JobID]) async throws -> Int
    /// Return one claimed job to the pending frontier (SPEC B-12). Forwards to
    /// the mounted backend's `release(_:session:)`. Rust twin: `QueueKit::release`.
    public func release(_ jobID: JobID, session: SessionID) async throws
}
```

`reply` rejects a non-terminal status with `invalidTerminalStatus`
before any storage mutation (SPEC § 4, I-7).

**Known divergence (BUG K-555).** On the Filesystem backend, a crash
between the signal publish and the done move in `reply(to:status:artifacts:)`
/ `reply(batch:)` leaves `done/<id>.signal` present and the job in `cur/`.
Every later `complete` / `completeBatch` attempt throws `EEXIST` at signal
publication; `awaitDrain` for that job never returns (the job stays in
`cur/`, so in-flight/outstanding stays nonzero) until the signal is cleared.
Stale-signal reclaim — remove a signal whose job is back in `cur/`
unclaimed — lands with S-39 item 3 in QueueKit 3.0.0, in all three ports,
with a red-first crash-then-remount test. Ruling S-51: no reclaim now, and
an existing signal is never replaced (SPEC B-4).

`reply(session:status:)` is the single-pass batch-completion twin of the
single-pass claim (SPEC I-3 / B-4a): it retires every still-`cur` job stamped
with one batch session in ONE update and returns the count completed, O(N)
instead of the O(N²) of N per-job `reply()` calls. It delegates to the
PersistenceKit backend's inherent `completeSession(_:status:)` (Rust
`complete_session`); on a backend without that fast path it returns `0`, and
the caller falls back to per-job `reply()`. It is the completion half of the
bulk-import path (the claim half is `drainAvailable`, which tags a whole drained
batch with one session). Non-terminal status is rejected as in `reply`.

`purgeCompleted(stream:submittedBefore:limit:) async throws -> Int` forwards
to the mounted backend and returns the number removed (SPEC B-10). It removes
at most `limit` done jobs of `stream` with submit HLC physical time strictly
less than `EpochMillis.from(cutoff)`, oldest submit HLC first (physical time,
logical count, node id). The cutoff is on **submit time, not finish time**
(S-301): only done jobs are removed, so the host chooses the retention window
with that distinction in mind. A nonpositive limit returns zero without any
storage access; new and cur jobs, other streams and checkpoint rows stay.
Repeated calls are idempotent once the qualifying jobs are gone. It validates
no stream id and reads no wall clock or file mtime. PersistenceKit done/blocked
refusals qualify; Filesystem refused files without signals and orphan signals
never do (R-321 item 2). Errors are those of the backend override above.
Rust's facade exposes `purge_completed`; neither facade substitutes a fallback
for a backend override.

`awaitDrain(pollInterval:timeout:)` is an await-empty latch: it blocks
until BOTH frontiers are clear, `pendingCount() == 0` (nothing waiting
in `new/`, and on the Filesystem backend nothing between the two claim
renames in `claim/`) AND `inFlight().isEmpty` (nothing claimed-but-unreplied in
`cur/`), read together as `outstandingCount() == 0`, then returns. A job leaves both frontiers only after a consumer
has drained it and called `reply(...)` (moving it to `done/`), so the
latch releases only after every enqueued job has been fully processed.
It returns PROMPTLY on an already-empty queue (first poll returns without
sleeping) and never hangs. The `timeout` is a PROGRESS-BASED deadline,
not a total monotonic-clock cap: it resets each time the outstanding count
(pending + in-flight) drops below its lowest observed value, and
`QueueError.drainTimeout(pending:inFlight:)` is thrown only when no
progress is observed for `timeout`. A slow-but-progressing drain (e.g.
CPU-bound encode workers starved by a fully parallel test suite) never
false-times-out; a genuinely stuck worker still fails within `timeout`.
Tracking the lowest observed count (not the last) means concurrent
enqueues cannot extend the deadline; only real completions do. The
maildir backend has no native completion event, so the latch polls
`outstandingCount()` on `pollInterval`. It is one snapshot, never two
separate reads: a reclaim (`cur` → `new`) landing between a pending read and
an in-flight read would make both zero and release the latch early; a concurrent drain worker's progress
is observed on the next poll. This is the signal bulk callers (importer,
gauntlet) use to know a batch of enqueued work has finished.

`awaitDrain(stream:pollInterval:timeout:)` is the stream-scoped twin
(the stream-scoped drain contract): on a shared per-estate queue a single drainer
processes only its own stream, so the barrier polls
`outstandingCount(stream:)` (the stream's pending plus in-flight, one
snapshot) and never
blocks on other streams' jobs (the post-T4/T6 encode-stall). Same
progress-based deadline, scoped to the stream's outstanding count.

Rust parity: the Rust `QueueKit<B>` facade exposes an identical method set:

```rust
impl<B: QueueBackend> QueueKit<B> {
    pub fn new(backend: B) -> Self
    pub fn set_estate_tag(&self, tag: &str)        // telemetry estate tag; default "unknown"
    pub fn backend(&self) -> &B                     // the mounted backend
    pub fn send(&self, job: &Job) -> Result<(), QueueError>
    pub fn send_batch(&self, jobs: &[Job]) -> Result<usize, QueueError>
    pub fn drain(&self, limit: usize, now_epoch_secs: f64) -> Result<Vec<(Job, SessionId)>, QueueError>
    pub fn drain_for_stream(&self, stream: &StreamId, limit: usize, now_epoch_secs: f64)
        -> Result<Vec<(Job, SessionId)>, QueueError>
    pub fn watch<F>(&self, handler: F) -> Result<(), QueueError>
        where F: Fn(Job, SessionId) -> Result<(), QueueError> + Send + Sync + 'static
    pub fn reply(&self, job_id: &JobId, status: ObservationStatus,
                 artifacts: Vec<ArtifactRef>) -> Result<(), QueueError>
    #[must_use = "a return of 0 means the caller must fall back to per-job reply"]
    pub fn reply_session(&self, session: &SessionId, status: ObservationStatus)
        -> Result<usize, QueueError>
    pub fn reply_batch(&self, completions: &[(JobId, ObservationStatus)])
        -> Result<usize, QueueError>
    pub fn in_flight(&self) -> Result<Vec<Job>, QueueError>
    pub fn pending_count(&self) -> Result<usize, QueueError>
    pub fn pending_count_for_stream(&self, stream: &StreamId) -> Result<usize, QueueError>
    pub fn in_flight_count(&self) -> Result<usize, QueueError>
    pub fn in_flight_count_for_stream(&self, stream: &StreamId) -> Result<usize, QueueError>
    pub fn outstanding_count(&self) -> Result<usize, QueueError>
    pub fn outstanding_count_for_stream(&self, stream: &StreamId) -> Result<usize, QueueError>
    pub fn completed(&self, stream_id: Option<&StreamId>) -> Result<Vec<Job>, QueueError>
    /// Remove at most `limit` done jobs before the supplied submit-time cutoff,
    /// oldest submit HLC first, by forwarding to the mounted backend (B-10).
    pub fn purge_completed(&self, stream: &StreamId, submitted_before_ms: i64, limit: usize)
        -> Result<usize, QueueError>
    pub fn reclaim_in_flight_for_stream(&self, stream: &StreamId) -> Result<usize, QueueError>
    pub fn live_jobs(&self, stream: &StreamId) -> Result<Vec<Job>, QueueError>
    pub fn release_jobs(&self, ids: &[JobId]) -> Result<usize, QueueError>
    pub fn release(&self, job_id: &JobId, session: &SessionId) -> Result<(), QueueError>
    pub fn await_drain(&self, poll_interval: Duration, timeout: Duration) -> Result<(), QueueError>
    pub fn await_drain_for_stream(&self, stream: &StreamId,
        poll_interval: Duration, timeout: Duration) -> Result<(), QueueError>
}
```

The Rust `drain` and `drain_for_stream` take an explicit `now_epoch_secs: f64`
(wall-clock epoch seconds) for telemetry emission throttling; the Swift twin
reads `Date().timeIntervalSince1970` internally. This is a sanctioned signature
difference: in Rust the caller owns the clock value; in Swift the facade reads
it internally. The difference is noted in § 7.

`reclaim_in_flight_for_stream` delegates to `PersistenceKitBackend::reclaim_in_flight_for_stream`
when that backend is compiled in; returns `Ok(0)` for all other backends.
Gate requirement identical to Swift: call only after `DrainLease::try_acquire` succeeds.

`live_jobs` delegates to `PersistenceKitBackend::live_jobs` when that backend is
compiled in; returns `Ok(Vec::new())` for all other backends. As in Swift, that
empty list means the backend keeps no stream frontier to list, never that nothing
is owed: a caller that reads owed work through `live_jobs` mounts
`PersistenceKitBackend` (ADR 0312).

`release_jobs` delegates to `PersistenceKitBackend::release_jobs` when that
backend is compiled in; returns `Ok(0)` for all other backends. It moves only
the named ids that are still `cur` (ids are released in chunks of 500), so it
needs no lease and a repeat call returns 0.

**Release (SPEC B-12).** Swift `release(_ jobID: JobID, session: SessionID)
async throws`, Rust `release(&self, job_id: &JobId, session: &SessionId) ->
Result<(), QueueError>` and Python `release(job_id, session_id)` are on the
`QueueKit` facade and on both backends; the facade forwards to the mounted
backend. The job goes back to `new` keeping its id, stream and submit HLC, so
it is claimed again in its original order. Release writes no observation and
no signal, and the job is not done. Release touches no `QueueCheckpointStore`
row: a checkpoint the holder commits under the job's id before it releases
reads back unchanged on the next claim (PersistenceKit only; the Filesystem
backend has no checkpoints).

- **PersistenceKit:** one serializable update of the row with that id, that
  session and status `cur`. When that session does not hold the job it throws
  `jobNotFound` / returns `JobNotFound` and changes nothing.
- **Filesystem:** validates the id (`invalidIdentifier` / `InvalidIdentifier`
  for a bad one), finds the job file in `cur/` as `complete` does, renames it
  to `new/` without replacing, then fsyncs `new/`. It throws `jobNotFound` /
  `JobNotFound` when no job file with that id is in `cur/`, a missing `cur/`
  included. It does not check the session, so it cannot tell two holders of
  one id apart. A `cur/` that cannot be listed throws `backendUnavailable` /
  `BackendUnavailable` (Python `QueueError`), in `complete` as in `release`.
  A rename failure other than a vanished source throws `renameFailed` /
  `RenameFailed`.
- A backend with no `release` of its own throws `backendUnavailable` /
  returns `BackendUnavailable`, from the protocol and trait defaults.

On PersistenceKit, `release`, `releaseJobs` / `release_jobs` and
`reclaimInFlight(stream:)` / `reclaim_in_flight_for_stream` share the one
`cur`-to-`new` update; each differs only in which rows it selects.

### `QueueBackend` protocol methods

The contract the Interface delegates to (SPEC § 4). Backend method names
are `write`/`drainAvailable`/`watch`/`complete` (the Interface renames the
public verbs to send/drain/watch/reply).

**Swift:**

```swift
public protocol QueueBackend: Sendable {
    func write(_ job: Job) async throws
    // Default loops write; FilesystemBackend overrides with single-fsync bulk path.
    func writeBatch(_ jobs: [Job]) async throws -> Int
    // Claims at most `limit` pending jobs, oldest HLC first; repeat until empty
    // to take a whole backlog. Backends' watch loops use QueueClaim.defaultBatchLimit.
    func drainAvailable(limit: Int) async throws -> [(job: Job, sessionID: SessionID)]
    // Required, no default: claims only `stream`'s jobs, leaving every other
    // stream's jobs claimable. A conformer that omits it fails to compile.
    func drainAvailable(stream: StreamID, limit: Int) async throws -> [(job: Job, sessionID: SessionID)]
    func pendingCount() async throws -> Int
    // Default delegates to pendingCount(); PK and Filesystem backends override.
    func pendingCount(stream: StreamID) async throws -> Int
    func watch(handler: @escaping @Sendable (Job, SessionID) async throws -> Void) async throws
    func complete(_ jobID: JobID, status: ObservationStatus, artifacts: [ArtifactRef]) async throws
    // Default loops complete in order and throw on the first missing or repeated id;
    // FilesystemBackend overrides with one-scan/one-fsync and skips such ids.
    func completeBatch(_ completions: [(jobID: JobID, status: ObservationStatus)]) async throws -> Int
    func inFlight() async throws -> [Job]
    // Counts without reading job rows. Defaults count/filter inFlight();
    // PersistenceKitBackend overrides with one SQL aggregate.
    func inFlightCount() async throws -> Int
    func inFlightCount(stream: StreamID) async throws -> Int
    // Pending + in-flight as ONE snapshot (the await-empty latch polls it).
    // Default reads pending then in-flight; PersistenceKitBackend overrides
    // with one SQL aggregate over status IN ('new','cur').
    func outstandingCount() async throws -> Int
    func outstandingCount(stream: StreamID) async throws -> Int
    func completed(streamID: StreamID?) async throws -> [Job]
    /// Remove at most `limit` done jobs by submit-time cutoff, oldest HLC first;
    /// a requirement so existential calls reach the conformer's override (B-10).
    func purgeCompleted(stream: StreamID, submittedBefore cutoff: Date, limit: Int) async throws -> Int
    /// Greatest submittedAt among the stream's pending and in-flight jobs; nil when
    /// there are none. Claims nothing (B-5).
    func newestSubmittedAt(stream: StreamID) async throws -> HLC?
    /// Return one claimed job to new (SPEC B-12).
    func release(_ jobID: JobID, session: SessionID) async throws
}

public extension QueueBackend {
    /// Throws backendUnavailable ("release unsupported by the mounted backend").
    func release(_ jobID: JobID, session: SessionID) async throws { /* throws backendUnavailable */ }
    /// A conformer without its own done store has nothing to purge (R-315).
    func purgeCompleted(stream: StreamID, submittedBefore cutoff: Date, limit: Int) async throws -> Int { 0 }
    /// The protocol cannot list new without claiming, so the default throws
    /// backendUnavailable rather than a nil that reads as empty.
    func newestSubmittedAt(stream: StreamID) async throws -> HLC? { /* throws backendUnavailable */ }
}
```

**Rust:**

```rust
/// Boxed handler type for `watch` — keeps `QueueBackend` dyn-compatible.
pub type WatchHandler = Box<dyn Fn(Job, SessionId) -> Result<(), QueueError> + Send + Sync>;

pub trait QueueBackend: Send + Sync {
    fn write(&self, job: &Job) -> Result<(), QueueError>;
    // Default loops write; FilesystemBackend overrides with single-fsync bulk path.
    fn write_batch(&self, jobs: &[Job]) -> Result<usize, QueueError> { /* default */ }
    // Claims at most `limit` pending jobs, oldest HLC first; repeat until empty
    // to take a whole backlog. Watch loops use DEFAULT_CLAIM_BATCH_LIMIT (2,048).
    fn drain_available(&self, limit: usize) -> Result<Vec<(Job, SessionId)>, QueueError>;
    // Required, no default: claims only `stream`'s jobs, leaving every other
    // stream's jobs claimable. A backend that omits it fails to COMPILE.
    fn drain_available_for_stream(&self, stream: &StreamId, limit: usize)
        -> Result<Vec<(Job, SessionId)>, QueueError>;
    fn complete(&self, job_id: &JobId, status: ObservationStatus,
                artifacts: Vec<ArtifactRef>) -> Result<(), QueueError>;
    // Default loops complete in order and throw on the first missing or repeated id;
    // FilesystemBackend overrides with one-scan/one-fsync and skips such ids.
    fn complete_batch(&self, completions: &[(JobId, ObservationStatus)])
        -> Result<usize, QueueError> { /* default */ }
    /// Return one claimed job to new (SPEC B-12). The default returns
    /// Err(BackendUnavailable("release unsupported by the mounted backend")).
    fn release(&self, job_id: &JobId, session: &SessionId)
        -> Result<(), QueueError> { /* Err(BackendUnavailable) */ }
    fn in_flight(&self) -> Result<Vec<Job>, QueueError>;
    // Count without reading job rows. Defaults count/filter in_flight();
    // PersistenceKitBackend overrides with one SQL aggregate.
    fn in_flight_count(&self) -> Result<usize, QueueError> { /* default */ }
    fn in_flight_count_for_stream(&self, stream: &StreamId)
        -> Result<usize, QueueError> { /* default */ }
    // Pending + in-flight as ONE snapshot (await_drain polls it). Default
    // reads pending then in-flight; PersistenceKitBackend overrides with one
    // SQL aggregate over status IN ('new','cur').
    fn outstanding_count(&self) -> Result<usize, QueueError> { /* default */ }
    fn outstanding_count_for_stream(&self, stream: &StreamId)
        -> Result<usize, QueueError> { /* default */ }
    fn completed(&self, stream_id: Option<&StreamId>) -> Result<Vec<Job>, QueueError>;
    /// Purge done jobs by submit-time cutoff (B-10); no done store means no
    /// removals, so conformers without an override keep their jobs (R-315).
    fn purge_completed(&self, stream: &StreamId, submitted_before_ms: i64, limit: usize)
        -> Result<usize, QueueError> { Ok(0) }
    /// Greatest submitted_at among the stream's pending and in-flight jobs;
    /// None when there are none (B-5). The default errs with
    /// BackendUnavailable: the trait cannot list new without claiming.
    fn newest_submitted_at(&self, stream: &StreamId)
        -> Result<Option<HLC>, QueueError> { /* Err(BackendUnavailable) */ }
    // Required, no default: a backend that forgets these must fail to COMPILE.
    fn pending_count(&self) -> Result<usize, QueueError>;
    fn pending_count_for_stream(&self, stream: &StreamId)
        -> Result<usize, QueueError> { /* default delegates to pending_count */ }
    fn watch(&self, handler: WatchHandler) -> Result<(), QueueError>;
    // Hidden from the docs (#[doc(hidden)]); the facade's drain calls it. Ok(None)
    // is a pass the claim gate refused (SPEC B-11). The default runs the plain
    // drain and returns Some; both backends override it with their gated pass.
    fn claim_pass(&self, stream: Option<&StreamId>, limit: usize)
        -> Result<Option<Vec<(Job, SessionId)>>, QueueError> { /* default */ }
    // Default impls: progress-based deadline poll loop (see § 3 QueueKit docs).
    fn await_drain(&self, poll_interval: Duration, timeout: Duration)
        -> Result<(), QueueError> { /* default */ }
    fn await_drain_for_stream(&self, stream: &StreamId,
        poll_interval: Duration, timeout: Duration) -> Result<(), QueueError> { /* default */ }
    // Downcast hook: lets the facade specialise on PersistenceKitBackend for the
    // session batch-completion fast path (mirrors Swift `backend as? PKBackend`).
    fn as_any(&self) -> &dyn Any;
}
```

The Swift `purgeCompleted` protocol requirement has a default of zero, so
conformers without their own done store, including test doubles, compile
unchanged while `any QueueBackend` calls dispatch to an override. The Rust
trait's default is `Ok(0)` for the same reason (R-315).
`impl QueueBackend for Box<dyn QueueBackend>` forwards
`purge_completed(&self, stream: &StreamId, submitted_before_ms: i64, limit: usize)
-> Result<usize, QueueError>` to `(**self).purge_completed(stream,
submitted_before_ms, limit)`, so `Box<dyn QueueBackend>` reaches the underlying
backend rather than the zero-removal default.

`newestSubmittedAt(stream:)` / `newest_submitted_at` is a defaulted
requirement too, and is not on the `QueueKit` facade. It returns the greatest
`submittedAt` (`HLC`, from SubstrateTypes) among the stream's `new`, `claim/`
(Filesystem) and `cur` jobs, or `nil` / `None` when there are none, so a caller
reopening a queue can seed its one `HLCGenerator` past every stamp still
queued in that stream. It covers one stream only. It claims, moves, locks and
writes nothing, never reads `done` or other streams, and skips a job that does
not decode. The default throws `backendUnavailable` /
returns `Err(BackendUnavailable)` ("unsupported by the mounted backend"), never
a `nil` that reads as empty; both backends override it, and the
`Box<dyn QueueBackend>` implementation forwards it to the underlying backend.

`release(_:session:)` / `release` (SPEC B-12) is a defaulted requirement: the
default throws `backendUnavailable` / returns `Err(BackendUnavailable)`, so no
conformer has to change. Both backends override it, and the
`Box<dyn QueueBackend>` implementation forwards it. The Rust trait's
`claim_pass` is a defaulted, hidden member that implementers may leave at its
default; without an override the facade's drain claims as SPEC B-2 and no
claim gate applies. Both backends override it, and the `Box<dyn QueueBackend>`
implementation forwards it. Swift has no protocol member for the gated pass:
the facade asks the backend through an internal protocol both backends conform
to, and a conformer outside the package is drained ungated.

**Python:** the same surface duck-typed and synchronous (`write(job)`,
`drain_available() -> list[tuple[Job, str]]`, `watch(handler)`,
`complete(job_id, status, artifacts)`, `in_flight()`,
`completed(stream_id)`) on the Filesystem backend only.
`FilesystemBackend.purge_completed(stream_id: str, submitted_before_ms: int,
limit: int) -> int` and `QueueKit.purge_completed(stream_id: str,
submitted_before_ms: int, limit: int) -> int` carry B-10: the facade forwards
to the backend, which removes at most `limit` signalled done jobs submitted
strictly before the supplied epoch-millisecond cutoff, oldest submit HLC first,
then filename. A nonpositive limit returns zero without touching storage.
Unsignalled and unreadable files, orphan signals, new/cur jobs and other
streams stay. Listing failures raise `QueueError`, unlink failures raise
`WriteFailed`, and missing `done/` and concurrent `ENOENT` are handled as above.
`FilesystemBackend.release(job_id: str, session_id: str) -> None` and
`QueueKit.release(job_id: str, session_id: str) -> None` carry SPEC B-12 as
§ 3 states it for the Filesystem backend: `JobNotFound` when no job file with
that id is in `cur/`, `QueueError` when `cur/` cannot be listed, `RenameFailed`
on any other rename failure. `drain_available()` and `watch(handler,
poll_interval=0.2)` ask the bound claim gate (SPEC B-11); a refused watch pass
sleeps 200 ms and asks again.

**Known divergence (2026-10-14), Python.** The Python surface is narrower
than the contract above: `drain_available()` takes no `limit` and claims each
file with a single direct `new/` → `cur/` rename instead of the two-step
`claim/` claim (SPEC I-3), there is no reclaim and no stream-scoped drain, and
`queuekit/queue.py` has no `pending_count`, in-flight count or outstanding
count, and the backend has no `newest_submitted_at`. The contract is
unchanged; these are Python port defects (SPEC § 7).

### `reportQueueStats` (telemetry free function)

A public top-level async function that emits `queue.*` metrics after a
drain call. `QueueKit.drain(limit:)` and `QueueKit.drain(stream:limit:)` call
it after every claim, passing the facade's `estateTag` and the one
`QueueLatencyWindowBox` the `QueueKit` instance keeps across drain calls; a
caller that drains through a backend directly may call it the same way.

**Swift:**

```swift
public func reportQueueStats(
    backend: any QueueBackend,
    drained: [(job: Job, sessionID: SessionID)],
    drainStart: Double,
    now: Double,
    estateTag: String,
    window: QueueLatencyWindowBox
) async
```

Off-path cost is a single `Atomic<Bool>` load + branch when monitoring is
disabled: effectively zero overhead. When enabled, `window.sample` is called
on every drain tick (always accumulating the latency window) but all
`Intellectus.report` calls are rate-limited to at most once per 30 seconds
per estate stream, preventing the metric-table flood
observed in production (~6 M rows / 3 h at 100+ drains/sec).

Metrics emitted (namespace `queue.*`; tags `estate` and `kit = "QueueKit"`):

| Metric | Value |
|---|---|
| `queue.depth` | Pending count at emission time; omitted if `pendingCount()` fails: `queue.depth_unavailable` (value `1`) emitted instead to keep the failure observable without fabricating a false-zero depth |
| `queue.drain_count` | `drained.count` |
| `queue.idle_nonempty` | `1.0` when `depth > 0` and `drained.isEmpty`; `0.0` otherwise; omitted when depth is unknown |
| `queue.latency_p50_ms` | Median drain latency (ms) over the rolling window since last emission |
| `queue.latency_p95_ms` | 95th-percentile drain latency (ms) over the rolling window since last emission |
| `queue.head_of_line_age_s` | Age of the oldest drained job (seconds); `0.0` sentinel when `depth > 0` and drain returned nothing (job age is unknown without reading job records); omitted when depth is unknown and drain is also empty |

**Rust:** telemetry is emitted by the facade's private `report_drain_stats`,
which `QueueKit<B>::drain` and `drain_for_stream` call after every claim;
there is no public `report_queue_stats` free function in the Rust port. The
metric names, tags, values, the 30-second rate limit, and the depth-failure
rule (on a `pending_count()` error only `queue.depth_unavailable` is emitted,
and `queue.idle_nonempty` and the `0.0` head-of-line sentinel are suppressed)
are the same as Swift's. Two details differ (SPEC § 6): Rust measures the
drain latency with a monotonic clock and takes the emission time from the
caller's `now_epoch_secs`, where Swift reads the wall clock inside `drain`;
and the order the samples are reported in within one cycle differs.

## § 4: Errors

The error categories' meanings are in SPEC § 6; this is the shape.

**Swift:**

```swift
public enum QueueError: Error, Sendable {
    case directoryCreationFailed(path: String, underlying: Error)
    case writeFailed(underlying: Error)
    case renameFailed(from: String, to: String, underlying: Error)
    case decodingFailed(jobID: JobID, underlying: Error)
    case unknownTool(ToolName)
    case jobNotFound(JobID)
    case watcherFailed(underlying: Error)
    case staleTmpFile(path: String, age: TimeInterval)
    case backendUnavailable(detail: String)
    case invalidTerminalStatus(ObservationStatus)
    case drainTimeout(pending: Int, inFlight: Int)   // awaitDrain made no progress within its timeout
    /// A stream_id, job id, or other caller-supplied identifier contains a path
    /// separator (`/`, `\`), equals `.` or `..`, or contains an ASCII control
    /// character. Such identifiers can escape the queue root when used as
    /// filename components. Also, at write, a stream id and job id together
    /// longer than `QueueIdentifier.maxClaimIdentifierUTF8Bytes` UTF-8 bytes,
    /// or, at `acquireDrainLease`, a stream id longer than
    /// `QueueIdentifier.maxStreamIDUTF8Bytes`: its names could exceed NAME_MAX.
    case invalidIdentifier(id: String, reason: String)
    case counterExhausted   // Filesystem completion stamp has no successor (R-295); nothing written for that job
}
```

`drainTimeout` is thrown by `awaitDrain(...)` when the outstanding count
has neither cleared nor decreased within the timeout (the progress-based
deadline, § 3); it carries the last-observed depths (a non-zero
`inFlight` points at a stalled drain worker, a non-zero `pending` at a
worker that never claimed). Rust carries the matching
`DrainTimeout { pending, in_flight }` variant.

**Rust:**

```rust
pub enum QueueError {
    DirectoryCreationFailed(String),
    WriteFailed(String),
    RenameFailed { from: String, to: String, msg: String },
    DecodingFailed(String),
    UnknownTool(String),
    JobNotFound(String),
    WatcherFailed(String),
    StaleTmpFile { path: String, age_secs: f64 },
    BackendUnavailable(String),
    InvalidTerminalStatus(String),
    DrainTimeout { pending: usize, in_flight: usize },
    /// Identifier contains a path separator, `.`, `..`, or an ASCII control
    /// character, or a stream id / job id is over its UTF-8 byte limit.
    /// Swift parity: `QueueError.invalidIdentifier(id:reason:)`.
    InvalidIdentifier(String),
    CounterExhausted,
}
```

The Rust enum carries all thirteen categories one-to-one with the Swift
cases; it collapses each Swift associated `Error`/path value into a
single `String` message (and `ToolName`/`JobID`/`ObservationStatus`
payloads into their raw `String`), and renames the stale-tmp age field
to `age_secs` for clarity. Python raises `QueueError` and its subclasses
(`queuekit/errors.py`: `WriteFailed`, `RenameFailed`, `JobNotFound`,
`InvalidTerminalStatus`, `InvalidIdentifier`, `DecodingFailed`,
`CounterExhausted`), each carrying a message; `QueueError`,
`InvalidIdentifier`, `DecodingFailed` and `CounterExhausted` are exported
from the package root. The behavioural contract (SPEC § 6)
is identical across ports.

`release` (SPEC B-12, § 3) raises these categories: `jobNotFound` /
`JobNotFound` (PersistenceKit: that session does not hold the job, nothing
changed; Filesystem: no job file with that id in `cur/`, a missing `cur/`
included); `backendUnavailable` / `BackendUnavailable`, Python `QueueError`
(Filesystem `complete` and `release` when `cur/` cannot be listed; a
PersistenceKit storage failure; a mounted backend with no `release`);
`invalidIdentifier` / `InvalidIdentifier` (Filesystem, a bad job id); and
`renameFailed` / `RenameFailed` (Filesystem, any rename failure other than a
vanished source). A refused claim gate (SPEC B-11) raises nothing: the pass
returns an empty result.

## § 5: Conformance test entry points

Every suite runs through the repository's `make` targets, from the
repository root.

**Swift:**

```
make test-one DIR=packages/kits/QueueKit
```

`Package.swift` declares one test target, `QueueKitTests`. Its files are
listed in § 1; among them `ConformanceTests.swift` checks the byte-identity
vectors of SPEC C-7 under `Tests/QueueKitTests/Fixtures/` (generated by
`FixtureGenerator.swift`), `PayloadDecodeRefusalTests.swift` and
`JSONFormsTests.swift` read the shared fixtures of C-8 and C-9, and
`PersistenceKitBackendPostgreSQLTests.swift` runs only when a PostgreSQL test
server is configured.

**Rust:**

```
make test-one DIR=packages/kits/QueueKit/rust               # default features plus persistencekit
make test-one-no-features DIR=packages/kits/QueueKit/rust   # default features only
```

The crate's default features are `filesystem` and `watch`, so the default
build's `watch()` is evented through the `notify` crate and falls back to a
200 ms poll when the watcher cannot be set up (SPEC B-3). `make test-one`
also passes the `persistencekit` feature, which the crate's test metadata
names. The tests under `rust/tests/` are one program: `tests/main.rs` lists
each file as a module (`autotests` is off, so a file not listed there does
not run), and one file's tests run with the filter `<module>::`. The tests
that need `persistencekit` are gated on it. Whole files: `checkpoints`,
`checkpoint_probe`, `await_drain_snapshot` and `release_jobs` (each opens
with `#![cfg(feature = "persistencekit")]`), and `parity` (gated on its `mod`
line in `tests/main.rs`); they compile to no tests without it. Single cases
inside a file: `bounded_claim`, `identifier_length_limit`,
`reclaim_in_flight` and `stream_scoped` keep their Filesystem cases and gate
the PersistenceKit ones. The integration tests under `rust/tests/integration/`
are a second program, `tests/integration/main.rs` (the `integration` test
target, `test = false`); its `claim_gate` and `release` modules gate their
PersistenceKit cases the same way. `make test-one-no-features` runs the crate without
`persistencekit` but still with the default `watch` feature.
`watch_polling` covers the poll-only build (the `watch` feature disabled:
`--no-default-features --features filesystem`), for which the repository
has no `make` target; in the default build it compiles to nothing, and the
poll loop is exercised there through `watch_evented`'s forced-fallback cases.

**Python:**

```
make test-one DIR=packages/kits/QueueKit/python
```

(`test_conformance.py` consumes the Swift-generated fixtures;
`test_filesystem_backend.py` exercises the lifecycle;
`test_payload_decode_refusal.py` reads the shared payload fixture, SPEC C-8.)

## § 6: Examples

```swift
import QueueKit
import SubstrateTypes

// Filesystem backend at a queue root.
let q = try QueueKit(root: queueRoot, hlcGenerator: gen)

// Sender: encode a domain payload, submit, forget who runs it (SPEC I-1).
let job = Job(id: .generate(), streamID: StreamID(rawValue: "estate-7"),
              submittedAt: hlc, payload: encodedPayload)
try await q.send(job)

// Receiver: drain claims up to `limit` available jobs in HLC order (SPEC B-2),
// then replies with a terminal observation (SPEC B-4).
for (job, _session) in try await q.drain(limit: QueueClaim.defaultBatchLimit) {
    let artifacts: [ArtifactRef] = [.commitHash(sha)]
    try await q.reply(to: job.id, status: .done, artifacts: artifacts)
}

// Long-running watcher (SPEC B-3): wakes, re-drains, handles in order.
try await q.watch { job, session in
    try await process(job, session)
    try await q.reply(to: job.id, status: .done, artifacts: [])
}
```

```swift
// PersistenceKit / InMemory backend (the GeniusLocusKit serial-lane shape).
// Create: declare the schema on this storage instance before mounting (SPEC B-9).
try await PersistenceKitBackend.openSchema(on: storage)
let q2 = QueueKit(backend: PersistenceKitBackend(storage: storage))

// Attach: a second instance over a table another opener already created
// registers the declaration on itself; the first instance's open does not count.
try await otherStorage.openExisting(schema: QueueKitSchema.declaration())
let q3 = QueueKit(backend: PersistenceKitBackend(storage: otherStorage))
```

```rust
// Rust: the same two forms.
PersistenceKitBackend::open_schema(&*storage)?;                       // create
let q2 = QueueKit::new(PersistenceKitBackend::new(storage.clone()));
other_storage.open_existing(&QueueKitSchema::declaration())?;         // attach
let q3 = QueueKit::new(PersistenceKitBackend::new(other_storage));
```

---

## § 7: Swift/Rust Concordance

Records the deliberate differences and sanctioned equivalences between the
Swift and Rust ports. The parity gate is functional behaviour, not syntax.

### `ToolName`

| Swift | Rust |
|---|---|
| `public struct ToolName: Sendable, Hashable, Codable, RawRepresentable { public let rawValue: String }` | `pub struct ToolName(pub String);` |
| `init(rawValue:)` | `ToolName::new(impl Into<String>)` |
| `rawValue` property | `raw_value() -> &str` method |
| Allowlist validation: not on the struct; callers validate at call sites | `validate(&[ToolName]) -> Result<(), QueueError>` method on the struct |

Both ports carry the same semantics: `ToolName` is a string wrapper for a
tool identifier; validation against a caller-supplied allowlist yields
`unknownTool` / `UnknownTool` on mismatch.

### `QueueKitSchema`

| Swift | Rust |
|---|---|
| `public enum QueueKitSchema` (caseless enum as namespace) | `pub struct QueueKitSchema` (unit struct as namespace) |
| `static let kitID = "QueueKit"` | `const KIT_ID: &'static str = "QueueKit"` |
| `static let version = 1` | `const VERSION: i32 = 1` |
| `static func declaration() -> SchemaDeclaration` | `fn declaration() -> SchemaDeclaration` |
| `public let queueKitTableName = "queuekit_jobs"` (module-level) | `pub const QUEUE_KIT_TABLE_NAME: &str = "queuekit_jobs"` (module-level) |

Schema shape is identical: same table name, same 12-column set, same 3
indices, `append_only = false` enforced in both ports.

### `PersistenceKitBackend`

| Swift | Rust |
|---|---|
| `public final class PersistenceKitBackend: QueueBackend, @unchecked Sendable` | `pub struct PersistenceKitBackend` implementing `QueueBackend` trait |
| `init(storage: any Storage, claimGate: (any QueueClaimGate)? = nil)` | `new(storage: Arc<dyn Storage>)`, then `with_claim_gate(self, gate: Arc<dyn QueueClaimGate>) -> Self` to bind a gate (SPEC B-11) |
| `release(_ jobID: JobID, session: SessionID) async throws` | `release(&self, job_id: &JobId, session: &SessionId) -> Result<(), QueueError>` (trait method) |
| `static func openSchema(on storage: any Storage) async throws` | `fn open_schema(storage: &dyn Storage) -> Result<(), QueueError>` |
| Attach: `storage.openExisting(schema: QueueKitSchema.declaration())` | Attach: `storage.open_existing(&QueueKitSchema::declaration())` |
| All methods `async throws` (Swift actor concurrency) | All methods synchronous `Result` (Rust Storage trait is sync) |
| `storage.transaction(isolation: .serializable) { txn -> T in ... }` returns generic T | `storage.transaction(IsolationLevel::Serializable, &mut \|txn\| { ... })` captures results via environment |
| `storage.observer.observe(table:events:)` returns `AsyncStream<TableChange>` | `storage.observer().observe(table, events)` returns `mpsc::Receiver<TableChange>` |
| `purgeCompleted(stream:submittedBefore:limit:) async throws -> Int` | `purge_completed(&self, stream: &StreamId, submitted_before_ms: i64, limit: usize) -> Result<usize, QueueError>` |
| `newestSubmittedAt(stream:) async throws -> HLC?` | `newest_submitted_at(&self, stream: &StreamId) -> Result<Option<HLC>, QueueError>` |

`newestSubmittedAt` / `newest_submitted_at` runs one query over the stream's
rows with status `new` or `cur`, decodes them, and returns the greatest stamp,
by HLC order, among the rows that decode (SPEC B-5).

The purge overrides select ids and delete them in one serializable transaction,
with an exact done-status and stream fence; done/blocked refusals qualify,
checkpoints never do (SPEC B-10).

Behavioural invariants are identical in both ports: write is a bare insert
(no enclosing transaction), drain uses a serializable atomic claim with a
`status="new"` guard and returns only the rows it reads back under its own
session (SPEC I-3), watch uses the observer as a wake signal and
re-reads through `drainAvailable(limit:)`, complete guards on `status="cur"`.
The opening contract is the same in both ports (SPEC B-9): the declaration is
registered on each storage instance, by `openSchema` / `open_schema` or by the
attach form, before that instance's first read or write; mounting opens
nothing; an undeclared instance refuses row operations only; and a failure the
storage raises maps to `writeFailed` / `WriteFailed` from write and write batch
and to `backendUnavailable` / `BackendUnavailable` from every other operation,
`openSchema` / `open_schema` included, while a `watch` handler's error passes
through as produced (Rust's observer subscription failure is `WatcherFailed`).

### `QueueError` variants

| Swift | Rust | Notes |
|---|---|---|
| `directoryCreationFailed(path:, underlying:)` | `DirectoryCreationFailed(String)` | Rust collapses path+error into one message |
| `writeFailed(underlying:)` | `WriteFailed(String)` | PersistenceKit backend: a failure the storage raises in `write` / `writeBatch` (Rust `write`, `write_batch`), including an insert on an instance without the QueueKit declaration (SPEC B-9, § 6) |
| `renameFailed(from:, to:, underlying:)` | `RenameFailed { from, to, msg }` | Struct variant matches Swift's associated-value shape |
| `decodingFailed(jobID:, underlying:)` | `DecodingFailed(String)` | A stored job row or job file that does not decode, including extensions that do not parse as a JSON object (SPEC I-6). Raised by the row decode (Swift internal `PersistenceKitBackend.decodeRow`, `underlying` a `StoredJobUnreadable(column:)` or the JSON decode error; Rust `pub fn PersistenceKitBackend::decode_row`, text naming the job id and column). A job file whose `payload` is not base64url or whose `extensions` is missing or not an object is refused too: Rust `job::decode_job` returns `serde_json::Error` for it (it becomes `DecodingFailed` only through `From`), Swift `Job.init(from:)` throws `DecodingError`, and Python `decode_job` raises `DecodingFailed`; the Filesystem drain discards the error and isolates the file. A drain never throws it: it retires the claimed job to `done`/`blocked` (SPEC B-6) |
| `unknownTool(ToolName)` | `UnknownTool(String)` | Rust carries the raw name string instead of a ToolName wrapper |
| `jobNotFound(JobID)` | `JobNotFound(String)` | Rust carries the raw ID string |
| `watcherFailed(underlying:)` | `WatcherFailed(String)` | |
| `staleTmpFile(path:, age:)` | `StaleTmpFile { path: String, age_secs: f64 }` | Swift's `age: TimeInterval` = f64 seconds; Rust field named `age_secs` for clarity |
| `backendUnavailable(detail:)` | `BackendUnavailable(String)` | PersistenceKit backend: a failure the storage raises in any operation other than write / write batch, in `openSchema` / `open_schema`, or in any `QueueCheckpointStore` operation, including a row operation on an instance without the QueueKit declaration (SPEC B-9, § 6); carries the storage error's description. Never a raw `StorageError`, an empty result or nil/None. Errors from caller code (a `watch` handler, the Swift `withDeferredCheckpoints` body) are not remapped to it |
| `invalidTerminalStatus(ObservationStatus)` | `InvalidTerminalStatus(String)` | Rust carries the raw status string |
| `drainTimeout(pending:, inFlight:)` | `DrainTimeout { pending: usize, in_flight: usize }` | Thrown by `awaitDrain` / `await_drain` (both overloads) when the outstanding count makes no progress within the timeout; carries the last-observed depths |
| `invalidIdentifier(id:, reason:)` | `InvalidIdentifier(String)` | Rust collapses id+reason into one message |
| `counterExhausted` | `CounterExhausted` | Thrown by Filesystem `complete` / `completeBatch` (Rust `complete_batch`) when the completion stamp has no successor (R-295); nothing written for that job (SPEC B-4, § 6) |

### Identifier types: `JobId`/`JobID`, `StreamId`/`StreamID`, `SessionId`/`SessionID`

The `Id` vs `ID` suffix difference is a **sanctioned Rust-idiom non-gap**.
Swift uses `ID` (the conventional Apple/Swift uppercase acronym form);
Rust uses `Id` (the conventional Rust CamelCase form). No rename is
required or intended. This is recorded here as the canonical reference so
later readers do not re-open the question.

| Swift | Rust | Status |
|---|---|---|
| `JobID` | `JobId` | Sanctioned idiom difference: no rename |
| `StreamID` | `StreamId` | Sanctioned idiom difference: no rename |
| `SessionID` | `SessionId` | Sanctioned idiom difference: no rename |

### `Job` and `SignalFile`

| Swift | Rust | Notes |
|---|---|---|
| `public struct Job: Sendable, Codable, Identifiable, Hashable` | `pub struct Job` | Wire model for a queued unit of work. Fields: `id`/`id` (JobID/JobId), `streamID`/`stream_id` (StreamID/StreamId), `submittedAt`/`submitted_at` (HLC), `priority`/`priority` (Int/i64), `payload`/`payload` (Data/Vec<u8>), `extensions`/`extensions` ([String:CodableValue]/Map<String,CodableValue>). Serializes to canonical JSON (sorted keys, no whitespace). |
| `public struct SignalFile: Sendable, Codable` | `pub struct SignalFile` | Completion signal written to `done/`. Fields: `jobID`/`job_id`, `status`/`status` (ObservationStatus), `artifacts`/`artifacts` ([ArtifactRef]/Vec<ArtifactRef>), `completedAt`/`completed_at` (HLC). |

### `ArtifactRef`

| Swift | Rust | Notes |
|---|---|---|
| `public enum ArtifactRef: Sendable, Hashable, Codable` | `pub enum ArtifactRef` | Four cases: `filePath`/`FilePath`, `commitHash`/`CommitHash`, `signalFile`/`SignalFile`, `trajectoryStepID`/`TrajectoryStepId` (Swift `ID` / Rust `Id`: sanctioned idiom difference). Each wraps a single `String`. Wire encoding: `{"type": "...", "value": "..."}`. |

### `CodableValue`

| Swift | Rust | Notes |
|---|---|---|
| `public indirect enum CodableValue: Sendable, Codable, Hashable` | `pub type CodableValue = serde_json::Value` | Recursive JSON-compatible value type. Swift: closed enum cases `null`, `bool(Bool)`, `int(Int)`, `double(Double)`, `string(String)`, `array([CodableValue])`, `object([String:CodableValue])`. Rust: type alias for `serde_json::Value` (same structural shape; isomorphic). Both survive `send()`/`drain()` round-trip verbatim (SPEC § 6). The Swift declaration uses `indirect` because the enum is recursive; the audit regex does not match `public indirect enum`: this is an audit regex limitation, not a parity gap. |

### `QueueKit` facade

| Swift | Rust | Notes |
|---|---|---|
| `public final class QueueKit: Sendable` | `pub struct QueueKit<B: QueueBackend>` | Both wrap a backend behind the four permanent method names. |
| `drain(limit:) async throws -> [...]` | `drain(&self, limit: usize, now_epoch_secs: f64) -> Result<[...], QueueError>` | Rust takes `now_epoch_secs` explicitly for telemetry throttling; Swift reads `Date().timeIntervalSince1970` internally. Sanctioned difference. |
| `drain(stream:limit:) async throws -> [...]` | `drain_for_stream(&self, stream, limit, now_epoch_secs)` | Same `now_epoch_secs` difference as `drain`. |
| `estateTag: String` (stored property) | `set_estate_tag(&self, tag: &str)` | Swift: read-write stored property; Rust: mutating method (interior mutability via `Mutex<String>`). |
| `reply(session:status:) -> Int` | `reply_session(&self, session, status) -> Result<usize, QueueError>` annotated `#[must_use]` | Semantics identical; Rust marks it `must_use` to enforce the fallback check. |
| `reply(batch:) -> Int` | `reply_batch(&self, completions) -> Result<usize, QueueError>` | Job-list batch completion. Same semantics. |
| `reclaimInFlight(stream:) -> Int` | `reclaim_in_flight_for_stream(&self, stream) -> Result<usize, QueueError>` | Snake-case per Rust idiom. Same gate requirement (DrainLease). |
| `liveJobs(stream:) -> [Job]` | `live_jobs(&self, stream) -> Result<Vec<Job>, QueueError>` | Snake-case per Rust idiom. Same semantics: the stream's `new` and `cur` jobs; empty on a backend without the shared frontier, which means "cannot list", never "nothing owed" (ADR 0312). |
| `releaseJobs(_:) -> Int` | `release_jobs(&self, ids) -> Result<usize, QueueError>` | Snake-case per Rust idiom. Same semantics: named `cur` jobs back to `new`, no lease needed. |
| `release(_ jobID: JobID, session: SessionID) async throws` | `release(&self, job_id: &JobId, session: &SessionId) -> Result<(), QueueError>` | SPEC B-12: forwards to the mounted backend. Python facade: `release(job_id, session_id) -> None`. |
| `init(root:hlcGenerator:claimGate:)` binds a claim gate on the Filesystem backend it mounts | No gate parameter on `new(backend)`: bind the gate on the backend with `with_claim_gate` | SPEC B-11. Python facade: `QueueKit(root, node_id=1, claim_gate=None)`. |
| `purgeCompleted(stream:submittedBefore:limit:) async throws -> Int` | `purge_completed(&self, stream: &StreamId, submitted_before_ms: i64, limit: usize) -> Result<usize, QueueError>` | B-10: done jobs only, strict submit-HLC cutoff, oldest first, bounded count. Swift converts `Date` through `EpochMillis.from`; Rust takes epoch milliseconds. Python facade: `purge_completed(stream_id, submitted_before_ms, limit) -> int`. |

### `FilesystemBackend`

| Swift | Rust | Notes |
|---|---|---|
| `public final class FilesystemBackend: QueueBackend, @unchecked Sendable` | `pub struct FilesystemBackend` implementing `QueueBackend` trait | POSIX maildir backend. Swift: `init(root: URL, hlcGenerator: HLCGenerator) throws`. Rust: `pub fn with_hlc_generator(root: impl Into<PathBuf>, generator: HLCGenerator) -> Result<Self, QueueError>`, the twin of Swift's `init(root:hlcGenerator:)`; `new(root: impl Into<PathBuf>, node_id: i32) -> Result<Self, QueueError>` is the same with `HLCGenerator::new(node_id)`. Both implement the full `QueueBackend` surface (write/drain/watch/complete/pendingCount/cleanStaleTmp). Maildir structure (`tmp/`, `new/`, `claim/`, `cur/`, `done/`) is identical; `claim/` holds a job between the two claim renames and counts in `pendingCount`. A listing error other than a missing directory makes `pendingCount` / `pending_count` (both overloads) throw `backendUnavailable` / return `BackendUnavailable` in both ports; for `newestSubmittedAt` / `newest_submitted_at`, see its row below. |
| `purgeCompleted(stream:submittedBefore:limit:) async throws -> Int` | `purge_completed(&self, stream: &StreamId, submitted_before_ms: i64, limit: usize) -> Result<usize, QueueError>` | B-10: signalled, decodable done jobs only, ordered by submit HLC then filename. Job-before-signal unlink; refused files and orphan signals stay. Python backend exposes `purge_completed(stream_id, submitted_before_ms, limit) -> int` with the same contract. |
| `newestSubmittedAt(stream:) async throws -> HLC?` | `newest_submitted_at(&self, stream: &StreamId) -> Result<Option<HLC>, QueueError>` | B-5: lists `new/`, then `claim/`, then `cur/` (the order a job moves) and returns the greatest decodable `submittedAt` of the stream, or `nil` / `None`. A missing directory is empty. It skips only a file that disappears between listing and reading and a file that does not decode; any other listing or read error throws `backendUnavailable` / returns `BackendUnavailable` in both ports. No Python counterpart. |
| `init(root:hlcGenerator:claimGate:)` with `claimGate: (any QueueClaimGate)? = nil` | `with_claim_gate(self, gate: Arc<dyn QueueClaimGate>) -> Self` | SPEC B-11: the gated drain and watch pass. Python: `FilesystemBackend(root, node_id=1, claim_gate=None)`. |
| `completeBatch(_:) async throws -> Int`, `inFlight() async throws -> [Job]`, `completed(streamID:) async throws -> [Job]` | `complete_batch(&self, completions) -> Result<usize, QueueError>`, `in_flight(&self) -> Result<Vec<Job>, QueueError>`, `completed(&self, stream_id) -> Result<Vec<Job>, QueueError>` (trait methods) | SPEC section 6: `completeBatch` and `inFlight` list `cur/`; `completed` lists `done/`. A missing directory reads as empty: `completeBatch` completes 0, and `inFlight` and `completed` read no jobs. Any other listing failure throws `backendUnavailable` / returns `BackendUnavailable` (Rust: an entry the listing cannot return too), never an empty result. Python: `in_flight()` and `completed(stream_id)` follow the same rule and raise `QueueError`; Python has no `complete_batch`. |
| `release(_ jobID: JobID, session: SessionID) async throws` | `release(&self, job_id: &JobId, session: &SessionId) -> Result<(), QueueError>` (trait method) | SPEC B-12: `cur/` to `new/` by id, session not checked; `jobNotFound` / `JobNotFound` when no job file with that id is in `cur/`, `backendUnavailable` / `BackendUnavailable` when `cur/` cannot be listed. Python: `release(job_id, session_id) -> None`, raising `JobNotFound` / `QueueError`. |

### `QueueBackend` defaulted requirements

| Swift | Rust | Notes |
|---|---|---|
| Protocol requirement `purgeCompleted(stream:submittedBefore:limit:)` with default `0` | Trait method `purge_completed(&self, stream: &StreamId, submitted_before_ms: i64, limit: usize) -> Result<usize, QueueError>` with default `Ok(0)` | R-315: a conformer without a done store removes nothing. `any QueueBackend` and `Box<dyn QueueBackend>` dispatch to the underlying override; the Box implementation forwards. |
| Protocol requirement `newestSubmittedAt(stream:) -> HLC?` whose default throws `backendUnavailable` | Trait method `newest_submitted_at(&self, stream: &StreamId) -> Result<Option<HLC>, QueueError>` whose default returns `Err(BackendUnavailable)` | The protocol cannot list `new` without claiming, so the default reports "unsupported by the mounted backend" rather than an empty `nil`. Both backends override; the Box implementation forwards. |
| Protocol requirement `release(_:session:)` whose default throws `backendUnavailable` | Trait method `release(&self, job_id: &JobId, session: &SessionId) -> Result<(), QueueError>` whose default returns `Err(BackendUnavailable)` | SPEC B-12: no conformer must change. Both backends override; the Box implementation forwards. |
| No protocol member: the facade reaches the gated pass through an internal protocol both backends conform to | Hidden trait method `claim_pass(&self, stream: Option<&StreamId>, limit: usize) -> Result<Option<Vec<(Job, SessionId)>>, QueueError>`, defaulting to the plain drain | SPEC B-11: implementers may leave it at its default. Both backends override; the Box implementation forwards. |

### Python port `ToolName` coverage

The Python port (`packages/kits/QueueKit/python/`) has no `ToolName`
type and no allowlist validation. The Python port covers the Filesystem
backend only (SPEC § 7), and `ToolName` is a caller-validation concern
that falls outside the Filesystem byte-identity contract.

### Swift-only types (no Rust counterpart)

These types are present in the Swift port only. They are legitimately one-language: they depend on Apple-platform or orchestration-layer concepts that have no Rust equivalent in the current scope.

| Swift type | Source file | Reason for Swift-only |
|---|---|---|
| `MissionContext` | `Sources/QueueKit/Job.swift` | Carries Apple/CI worktree orchestration metadata (missionPath, worktree, branch, autonomyProfile, riskClass, baseCommit, priorTrajectoryID, inheritedSkills). This is a CI/dispatch layer concern embedded in the job extension field; the Rust port has no dispatch-layer concept and does not need to parse it. |
| `WireFormat` | `Sources/QueueKit/Job.swift` | Caseless-enum namespace for filename construction (`filename(for:)`, `sortableHLC(_:)`) and canonical JSON encoder/decoder. Rust provides equivalent free functions (`filename_for_job`, `sortable_hlc`, `encode_job`, `decode_job`) not as a namespace type; the audit regex does not match free functions by default. |
| `QueueLatencyWindowBox` | `Sources/QueueKit/QueueKitTelemetry.swift` | Thread-safe holder combining `QueueLatencyWindow` and the emission throttle under a single `Mutex`, preventing sample-array corruption from concurrent drain calls. The Rust `QueueKit<B>` facade achieves the same thread safety by holding `Mutex<QueueLatencyWindow>` directly: there is no equivalent public box type. See § 2 for the full type entry and `sample(_:now:interval:)` signature. |

### Types present in both Swift and Rust

These types have peers in both ports; they are listed here to record the concordance.

| Swift type | Rust type | Notes |
|---|---|---|
| `QueueLatencyWindow` | `pub struct QueueLatencyWindow` (`rust/src/facade.rs`) | Rolling latency-sample window for drain percentile telemetry. Concurrent drainers are legitimate, so access is lock-guarded: Swift wraps it in a `QueueLatencyWindowBox`; Rust holds `Mutex<QueueLatencyWindow>` on the facade. Both are `pub` re-exports. |
| `QueueClaimGate` | `pub trait QueueClaimGate: Send + Sync` (`rust/src/backend/queue_claim_gate.rs`) | The claim gate (SPEC B-11). Swift `mayClaim() async -> Bool`; Rust `may_claim(&self) -> bool`, synchronous like every Rust backend call; Python `QueueClaimGate.may_claim() -> bool`. All are public re-exports. |
| `DrainLease` | `pub struct DrainLease` (`rust/src/drain_lease.rs`) | Stream-keyed heartbeat-TTL drain lease. TTL, heartbeat interval, and file format are identical across ports (byte-compatible lease file). Swift uses `Date` for `now`; Rust takes `now_secs: f64` directly from the caller. |

---

*End of QueueKit Interface.*
