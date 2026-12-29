---
status: active
authors: MOOTx01 maintainers
date: 2026-12-28
version: 8.0.0
description: Public API surface for ConvergenceKit in both the Swift and Rust ports.
package: ConvergenceKit
languages: [swift, rust]
relates_to:
  - CONVERGENCEKIT_SPEC.md  (the contract this interface implements)
purpose: |
  Public API surface of ConvergenceKit in both ports: the SyncEngine
  protocol, the SyncManifest declaration model, the SyncRecord wire
  format and TypedValue boxing, the SyncReceipt / SyncEvent / SyncState
  value types, the SyncError enum, and the three backends (None,
  CloudKit, Federation). The companion SPEC carries the behavioral
  contracts (invariants I-1…I-12 and I-14, conformance C-1…C-16).
---

# ConvergenceKit Interface

## § 1: Package layout

**Swift:** `packages/kits/ConvergenceKit/`

- `Sources/ConvergenceKit/`: core: protocol + types + wire format
  - `SyncEngine.swift`: the `SyncEngine` protocol (SPEC § 4, I-1…I-3)
  - `SyncManifest.swift` and one file per type: `SyncManifest`, `SyncedTable`,
    `SyncDirection`, `ConflictPolicy`, `SyncReceipt`, `SyncEvent`, `SyncState`,
    `SyncError`
  - `SyncRecord.swift` and one file per type: `SyncRecord`, `SyncEventKind`,
    `PackedHLC`, `SyncValueMap`, `SyncValueBox`, `FingerprintWire`
  - `SyncMetadataField.swift`: the reserved `moot_sync_*` field names
    (package access)
  - `OutboundSyncAuthorizing.swift`, `OutboundDecision.swift`,
    `SyncManifest+AuthorizeOutbound.swift`, `SyncManifest+OutboundDecision.swift`:
    `OutboundSyncAuthorizing`, `OutboundDecision`, the `SyncManifest`
    authorization helpers
  - `AppliedBatch.swift`, `IntegrityHook.swift`: `AppliedBatch` and the
    post-apply hook invoker
  - `InboundRefusalLog.swift`: one-line refusal logging (package access)
  - `Projection.swift`: `Projection` (`excludedColumns` strip, storm-kill check)
  - `SyncTombstone.swift`, `TombstoneGC.swift`: `SyncTombstone`, `TombstoneGC`
  - `CKSideSchema.swift` (with `+Declaration` and `+Ensure`): `CKSideSchema`, the one `_ck_*` side-table schema
  - `FieldLWW/ColumnHLCMap.swift`, `FieldLWW/PackedHLC+Comparable.swift`: `ColumnHLCMap`, `PackedHLC.Comparable`
  - `FieldLWW/FieldLWWMerge.swift`: `FieldLWWMerge` (pure stateless merge)
  - `FieldLWW/ColumnHLCStore.swift`: `ColumnHLCStore` (side-table CRUD)
  - `Outbox/`: `OutboxEntry`, `OutboxStore` (durable outbound queue, `_ck_outbox`,
    with drop by row key)
  - `OutboundFenceStore.swift`: `OutboundFenceStore`, the expunge fence write for
    `_ck_outbound_fence` and `_fed_outbound_fence` (SPEC B-19)
  - `SkewQueue/`: `PendingSkewQueue`, `SkewReplay` (schema-skew hold, replay and
    drop by row key)
  - `DeviceRegistry/`: `DeviceIdentity`, `DeviceIdentityStore`, `DeviceSlot`,
    `SlotTable`, `ClaimDecision`, `VerifyResult` (node-ID slots 1–15)
  - `Loop/`: `PollTier`, `PollTierPolicy`, `OutboxDrainDebouncer`,
    `TombstoneGCSchedule`
  - `SecretSync/`: the SecretSync contracts and store protocols
- `Sources/ConvergenceKitNone/`: `NoSyncEngine` (default, SPEC § 5 B-1)
- `Sources/ConvergenceKitCloudKit/`: `CloudKitSyncEngine`,
  `CKRecordMapping`, `SyncMeta`, `DecodedRecord`, `ZonePushProof.swift`,
  `pushZoneBatch.swift` (`pushZoneBatch`), `ZoneSnapshot.swift` (`takeZoneSnapshot`)
  - `Engine/`: state actor, push and pull cycles, inbound apply, retry
    policy, CKError taxonomy, poll scheduler, tokens, sync metadata, zone
    subscription, remote wake, tombstone GC coordinator
  - `Registry/`: `SlotClaimOperation`, `EpochFence`, `SlotRecordMapping`
  - `Transport/CloudKitDatabaseProtocol.swift`: the test seam over `CKDatabase`
  - `SecretSync/`: the SecretSync CloudKit policy store, head
    compare-and-swap, freshness transport, zones and record types
- `Sources/ConvergenceKitFederation/`: `FederationSyncEngine` (with the
  side-table name constants `outboxTable` and `pendingSkewTable`),
  `Relay` (transport protocol), `FederationRelay` (in-process `Relay`),
  `SignedEnvelope`, `PayloadKind`, `envelopeSigningBytes(...)`,
  `LocalIdentity`, `PeerIdentity`, `FederationSignature`,
  `HyperplaneFamilySpec`, `PairingProposal`, `PairingAcceptance`,
  `proposalSigningBytes(_:)`
  - `FedOutboxEntry.swift`, `FedOutboxStore.swift`: `FedOutboxEntry`, `FedOutboxStore` (`_fed_outbox`,
    with drop by row key)
  - `Relay/`: `HostedRelay` (HTTPS), `LANRelay` and its TLS configuration,
    `RelayHTTPTransport`, `URLSessionRelayHTTPTransport`
  - `LAN/LANDiscovery.swift`: Bonjour discovery (`_mootx01-fed._tcp`)
- `Sources/ConvergenceKitAppleSecurity/`: the SecretSync crypto and
  custody layer over CryptoKit, Security and LocalAuthentication
- `Tests/ConvergenceKitConformance/`: shared fixture library;
  `Tests/ConvergenceKitConformanceTests/`: the cross-port conformance tests
  (`ColumnHLCMapConformanceTests`, `FederationJSONConformanceTests`), run once
  in their own test target; per-backend test targets; `Package.swift`
- `Tests/ConvergenceKitCloudKitTests/Harness/`: the sources of the
  `ConvergenceKitCloudKitTestSupport` product (`TwoEstateFixture.swift`,
  `ConvergenceReport.swift`, `FixtureError.swift`, `CloudZoneFake.swift`,
  `FaultInjector.swift`, `FaultScript.swift`, `FaultTarget.swift`,
  `CloudKitStateActor+TwoEstateFixture.swift`, `TwoEstateFixture+WriteLocal.swift`,
  `TwoEstateFixture+Convergence.swift`, `TwoEstateFixture+Inspection.swift`,
  `CloudZoneFake+ModifyRecords.swift`, `CloudZoneFake+CloudKitDatabaseProtocol.swift`)
- `Tests/ConvergenceKitFederationTestSupport/`: the sources of the
  `ConvergenceKitFederationTestSupport` product (`FederationDrainMarker.swift`,
  `FederationObserverDrainError.swift`, `FederationObserverDrain.swift`)

Seven library products: `ConvergenceKit`, `ConvergenceKitAppleSecurity`,
`ConvergenceKitNone`, `ConvergenceKitCloudKit`, `ConvergenceKitFederation`,
`ConvergenceKitCloudKitTestSupport` (the two-estate CloudKit harness, for
integration tests only) and `ConvergenceKitFederationTestSupport` (the
Federation observer-drain wait, for tests only).

**Rust:** `packages/kits/ConvergenceKit/rust/` (crate `convergence-kit`)

- `src/types.rs` (one file per type in `src/types/`): `SyncDirection`,
  `ConflictPolicy`, `SyncedTable`, `SyncManifest`, `SyncReceipt`, `SyncEvent`,
  `SyncState`, `SyncError`, `SyncResult`
- `src/record.rs` (pieces in `src/record/`): `SyncRecord`, `SyncEventKind`,
  `PackedHLC`, `FingerprintWire`, `SyncValueBox`, `SyncValueMap`, `ColumnHLCMap`
- `src/engine.rs`: the `SyncEngine` trait
- `src/none.rs` (in `src/none/`): `NoSyncEngine`
- `src/federation.rs` (pieces in `src/federation/`): `FederationSyncEngine`, `Relay` (transport
  trait), `FederationRelay` (in-process `impl Relay`), `SignedEnvelope`,
  `PayloadKind`, `envelope_signing_bytes`, `LocalIdentity`,
  `PeerIdentity`, `verify_signature`, `PairedPeer`, `load_or_mint_identity`,
  `fed_outbox_delete_entries`, `fed_pending_skew_delete_entries`,
  `fed_outbound_fence_entries`, `TOMBSTONE_GC_RETENTION_SECS`,
  `TOMBSTONE_GC_INTERVAL_MS`
- `src/federation/test_support.rs` (feature `test-support` only): re-exports
  `wait_for_observer_drain`, `FederationDrainMarker`,
  `FederationObserverDrainError` and `DEFAULT_OBSERVER_DRAIN_TIMEOUT`, each
  defined in its own file under `src/federation/test_support/`, and
  `seed_hlc_generator` (defined in `src/federation/seed_hlc_generator.rs`)
- `src/pairing.rs` (in `src/pairing/`): `HyperplaneFamilySpec`, `PairingProposal`,
  `PairingAcceptance`, `proposal_signing_bytes`
- `src/outbound_authorization.rs` (in `src/outbound_authorization/`): `OutboundSyncAuthorizing`,
  `OutboundDecision`, and the `SyncManifest::authorize_outbound` /
  `SyncManifest::outbound_decision` methods. This module is public but is
  not re-exported at the crate root: name its types through
  `convergence_kit::outbound_authorization::…`.

`lib.rs` re-exports `types`, `record`, `engine`, `none`, `federation` and
`pairing` at the crate root. With the `test-support` feature, which is off by
default, it also exposes the module `convergence_kit::test_support`; the
crate's own integration tests enable it through a dev-dependency on the crate
itself.

CloudKit, SecretSync and the AppleSecurity layer are Apple-only and are
intentionally omitted from the Rust version.

## § 2: Public types

### `SyncEngine`

The lifecycle protocol every backend conforms to (SPEC § 4, § 5).

**Swift:**

```swift
public protocol SyncEngine: Sendable {
    func enable(manifest: SyncManifest, storage: any Storage) async throws
    // A FederationSyncEngine released while enabled, without disable(), cancels its observer tasks (not awaited).
    // A CloudKitSyncEngine released while enabled, without disable(), cancels its storage-observer tasks (not awaited).
    // With enablePolling, release also ends its poll scheduler's loop and cancels its pending sleep (not awaited).
    // disable() waits for an outbound capture already in progress, including a suspended outbound authorizer, and remains the only deterministic teardown boundary.
    // enable and disable take effect one at a time, in arrival order; CloudKit disable also waits for a poll pull in flight.
    func disable() async throws
    func push() async throws -> SyncReceipt
    func pull() async throws -> SyncReceipt
    func subscribe() -> AsyncStream<SyncEvent>
    var state: SyncState { get async }
}
```

**Rust:** (synchronous, like PersistenceKit's port; `subscribe` returns
an mpsc `Receiver` rather than an `AsyncStream`). The bound is `Send`,
not `Send + Sync`: the engine owns `!Sync` mpsc ends and is driven through
exclusive `&mut self`, so the mutating verbs take `&mut self` (only the
read-only `state` is `&self`).

```rust
pub trait SyncEngine: Send {
    fn enable(&mut self, manifest: SyncManifest, storage: Arc<dyn Storage>) -> SyncResult<()>;
    // A FederationSyncEngine dropped while enabled, without disable(), stops its observers:
    // its Drop joins every worker except the one running the drop.
    fn disable(&mut self) -> SyncResult<()>;
    fn push(&mut self) -> SyncResult<SyncReceipt>;
    fn pull(&mut self) -> SyncResult<SyncReceipt>;
    fn subscribe(&mut self) -> std::sync::mpsc::Receiver<SyncEvent>;
    fn state(&self) -> SyncState;
}
```

### `SyncManifest`, `SyncedTable`, `SyncDirection`, `ConflictPolicy`

The declarative configuration of a sync session (SPEC § 4, I-4, I-5).

**Swift:**

```swift
public enum SyncDirection: String, Sendable, Codable {
    case bidirectional, pushOnly, pullOnly
}

public enum ConflictPolicy: String, Sendable, Codable {
    // default; incoming HLC vs durable local side metadata. A stale upsert
    // (incoming HLC < stored HLC) is silently dropped. A stale delete is dropped
    // when the stored HLC is live; on both backends a stored tombstone HLC does
    // not gate a delete: it applies, removing a row still present, and the larger
    // tombstone HLC is kept. Every winning apply writes the side metadata so the
    // next comparison has durable state.
    case lastWriterWinsByHLC
    // Insert-if-absent: a held row is never overwritten, whether the inbound
    // values are identical or differ (counted as pulled, not a conflict); SPEC B-4.
    // Remote deletes rejected unless allowsTombstones.
    case appendOnly
    case localWins             // receiver discards remote on conflict; remote deletes rejected
    case remoteWins            // receiver overwrites local on conflict unconditionally
    // Per-column HLC LWW. Wire carries ColumnHLCMap on SyncRecord (B-8).
    // Array/blob columns are atomic whole values — concurrent writes to the
    // same column lose the lower-HLC side. Rust twin: FieldLevelLWW (C-8).
    // Side tables: _ck_sync_meta_cols (CloudKit), _fed_sync_meta_cols (Federation).
    case fieldLevelLWW
}

public struct SyncedTable: Sendable, Codable {
    public let name: String
    public let direction: SyncDirection
    public let primaryKeyColumn: String
    public let conflictPolicy: ConflictPolicy
    public let allowsTombstones: Bool // default false; immutable-content retraction
    /// Columns excluded from sync; locally recomputed on every device.
    /// Locally recomputed columns stay local; declared artifacts may sync (SPEC I-14).
    public let excludedColumns: Set<String>
    public init(name: String, direction: SyncDirection = .bidirectional,
                primaryKeyColumn: String, conflictPolicy: ConflictPolicy = .lastWriterWinsByHLC,
                excludedColumns: Set<String> = [], allowsTombstones: Bool = false)
}

public enum HLCWireRepresentation: String, Sendable {
    case legacyPacked, fullWidthV2
}

public struct SyncManifest: Sendable {
    public var outboundAuthorizer: (any OutboundSyncAuthorizing)? // default nil
    public let hlcWireRepresentation: HLCWireRepresentation
    public let tableScopedRecordIDs: Bool
    public let kitID: String
    public let schemaVersion: Int
    public let zoneIdentifier: String
    public let tables: [SyncedTable]
    /// Columns to route through `CKRecord.encryptedValues` (CloudKit backend only).
    /// Key: table name. Value: set of column names to encrypt. Default `[:]` →
    /// byte-identical to pre-encryption behavior. Not wire-carried (local CloudKit
    /// encoding directive only). `moot_sync_*` columns and `_ck_*` tables are rejected
    /// by `validateEncryptedColumns()`. Registry records always stay plaintext.
    public let encryptedContentColumns: [String: Set<String>]
    /// Optional hook run after each inbound pull batch applies;
    /// use to restore cross-row or cross-table structural invariants that
    /// sync cannot maintain (Playground Rule 3). Not `Codable` — closures
    /// cannot be serialized; set at construction only.
    public var postApplyIntegrityHook: (@Sendable (AppliedBatch) async throws -> Void)?
    /// CloudKit-only must-succeed cursor barrier; distinct from nonfatal integrity hook.
    public var postApplyCommitBarrier: (@Sendable (AppliedBatch) async throws -> Void)?
    public init(kitID: String, schemaVersion: Int, zoneIdentifier: String, tables: [SyncedTable],
                encryptedContentColumns: [String: Set<String>] = [:],
                hlcWireRepresentation: HLCWireRepresentation = .legacyPacked,
                tableScopedRecordIDs: Bool = false,
                postApplyIntegrityHook: (@Sendable (AppliedBatch) async throws -> Void)? = nil,
                postApplyCommitBarrier: (@Sendable (AppliedBatch) async throws -> Void)? = nil)
    public func table(named name: String) -> SyncedTable?
    /// Validate `encryptedContentColumns`: rejects the entire `moot_sync_`
    /// namespace and `_ck_*` tables.
    public func validateEncryptedColumns() throws
}
```

**Rust:**

```rust
pub enum SyncDirection { Bidirectional, PushOnly, PullOnly }
pub enum ConflictPolicy {
    LastWriterWinsByHLC,
    AppendOnly,     // insert-if-absent, a held row is never overwritten; see B-4
    LocalWins, RemoteWins,
    FieldLevelLWW,  // per-column HLC LWW; see B-8
}

pub struct SyncedTable {
    pub name: String,
    pub direction: SyncDirection,           // serde default: Bidirectional
    pub primary_key_column: String,
    pub conflict_policy: ConflictPolicy,     // serde default: LastWriterWinsByHLC
    pub excluded_columns: HashSet<String>,   // serde default: empty
    pub allows_tombstones: bool,             // serde default: false
}
impl SyncedTable {
    pub fn new(name: impl Into<String>, primary_key_column: impl Into<String>) -> Self;
    pub fn with_tombstones(self) -> Self;
    pub fn with_direction(self, direction: SyncDirection) -> Self;
    pub fn with_conflict_policy(self, policy: ConflictPolicy) -> Self;
    pub fn with_excluded_columns(self, cols: impl IntoIterator<Item = impl Into<String>>) -> Self;
}

pub struct SyncManifest {
    pub kit_id: String,
    pub schema_version: i32,
    pub zone_identifier: String,
    pub tables: Vec<SyncedTable>,
    // Local runtime fields, skipped by serde; not transmitted to peers.
    pub post_apply_integrity_hook: Option<IntegrityHookFn>,
    pub outbound_authorizer: Option<Arc<dyn OutboundSyncAuthorizing>>,
}
impl SyncManifest {
    pub fn new(kit_id: impl Into<String>, schema_version: i32,
               zone_identifier: impl Into<String>, tables: Vec<SyncedTable>) -> Self;
    pub fn with_integrity_hook(self, hook: IntegrityHookFn) -> Self;
    pub fn table_named(&self, name: &str) -> Option<&SyncedTable>;
}
```

### `OutboundSyncAuthorizing` and post-apply integration

```swift
public protocol OutboundSyncAuthorizing: Sendable {
    func permitsOutbound(table: String, values: [String: TypedValue]) async throws -> Bool
}
// SyncManifest helpers:
// authorizeOutboundChange(_ change: TableChange) async throws -> TableChange?
// authorizeOutbound(_ record: SyncRecord) async throws -> SyncRecord
// outboundDecision(for change: TableChange) async -> OutboundDecision   // never throws

/// The observe-time verdict on one local change. A denial retracts an earlier
/// export (an update becomes a delete) or withholds a never-exported insert.
/// An authorizer error withholds and reports; it never retracts.
public enum OutboundDecision: Sendable {
    case send(TableChange)
    case withhold
    case withholdAfterError(any Error)
}
```

```rust
// Module `convergence_kit::outbound_authorization` (not re-exported at the crate root).
pub trait OutboundSyncAuthorizing: Send + Sync {
    fn permits_outbound(&self, table: &str,
        values: &BTreeMap<String, TypedValue>) -> SyncResult<bool>;
}
pub enum OutboundDecision { Send(TableChange), Withhold, WithholdAfterError(SyncError) }
// SyncManifest::outbound_decision(&self, change: TableChange) -> OutboundDecision  // never errors
pub type IntegrityHookFn =
    Arc<dyn Fn(&AppliedBatch) -> Result<(), SyncError> + Send + Sync>;
pub struct AppliedBatch {
    pub storage: Arc<dyn Storage>,
    pub applied_by_table: HashMap<String, Vec<Uuid>>,
    pub deleted_by_table: HashMap<String, Vec<Uuid>>,
}
// SyncManifest::authorize_outbound(&self, record: SyncRecord) -> SyncResult<SyncRecord>
```

Swift `AppliedBatch` exposes `storage`, `appliedByTable` and `deletedByTable`.
Both hooks run after nonempty applied batches; failure adds a receipt conflict
without rolling back rows. Hook writes use ordinary local origin. The CloudKit
commit barrier is separate: failure prevents cursor advancement but does not
undo already applied rows. The nonfatal integrity hook is used with independent
bounded recovery; acceptance pointers and checkpoints are excluded from sync.

The optional authorizer is injected locally, never inferred from incoming
sensitivity metadata. `permitsOutbound` (Rust `permits_outbound`) must return
and must not wait on the engine that owns the manifest (`enable`, `disable`,
`push` or `pull`): `disable` waits for a call in flight, so a call that waits
for the engine never returns. Engines recheck it immediately before transport encoding;
a denied cached payload becomes a body-free tombstone. A push may also withhold
an entry because the expunge fence names its key (SPEC B-19). That withholding
is not an authorizer verdict: it reports no authorizer error, retracts nothing,
and leaves the authorizer installed as defence in depth. `allowsTombstones` uses
the camelCase serialized key in both ports, defaults false when absent and is
omitted when false. It permits retraction of explicitly opted-in append-only
artifacts without changing diary/audit defaults.

### Production derived manifest and receiver composition

GLK's `DerivationTransferTables.manifest` / Rust `DerivationTransferTables::manifest`
is the production declaration also used by two-estate tests. It uses
`MootEstateDerivedV1`, the composite domain schema version, source drawers/nodes,
facts, result envelopes/parts, bindings/canonical rows, provider registrations,
renewable work claims, tunnels and diary. Registrations/claims use HLC LWW;
immutable fact/artifact tables opt into tombstones. GLK owns quality, coverage,
evidence, canonicalization and source-currentness checks; these are not new
ConvergenceKit conflict policies or wire types.

Swift declares encrypted source/fact/artifact/coordination content fields,
`.fullWidthV2` HLC and `tableScopedRecordIDs: true`. Scoped CloudKit record names
are `"<kitID>_<table>/<UUID>"`; decoding validates identity and preserves the
original typed primary key. Legacy UUID-only names remain readable and scoped
external deletes target one table. Federation carries table identity separately
and full-width HLC components; it has no CloudKit representation fields.
Local row clocks, optional column clocks and durable outbox insertion commit
atomically at observation before push (SPEC B-17).

The storage owner wraps `SensitivityFilteredStorage` in `DerivationSyncStorage`
and uses that same outer storage as engine input and `outboundAuthorizer`.
`DerivationReceiverConfiguration.load(directory:)` reads trusted local profile
metadata and receiver contracts without loading models. `DerivationSyncSession`
provides `installing(on:)` and `recover(now:limit:)`; Rust uses
`DerivationReceiverPolicies::install` and `recover`. Startup/ambient recovery
covers empty pulls and failed hooks. Product macOS composition lives in the
resident daemon (`DaemonSyncComposition`) with an authenticated app HTTP client;
the iOS sync owner composes the same domain contract. `SyncReceipt` measures
transport; GLK's `DerivationReceiverReport` measures domain acceptance separately.


**Note: `TableChange.origin`:** ConvergenceKit's echo suppression (SPEC
I-10) depends on an `origin: ChangeOrigin` field on PersistenceKit's
`TableChange` type. `ChangeOrigin` is either `local` (all caller-initiated
writes) or `syncApply` (writes issued by `applyInbound`). Shipped in
See `PERSISTENCEKIT_INTERFACE.md`
for the full `ChangeOrigin` signature.

### `SyncReceipt`, `SyncEvent`, `SyncState`

Cycle result, event stream payload, and coarse UI state (SPEC § 5,
B-2, B-3).

**Swift:**

```swift
public struct SyncReceipt: Sendable {
    public let pushed: Int
    public let pulled: Int
    public let conflicts: Int
    public let timestamp: Date
    public init(pushed: Int, pulled: Int, conflicts: Int, timestamp: Date = Date())
    public static let empty: SyncReceipt
}

public enum SyncEvent: Sendable {
    case remoteChangesApplied(count: Int)
    case pushCompleted(receipt: SyncReceipt)
    case peerConnected(identity: String)
    case peerDisconnected(identity: String, reason: String)
    case error(SyncError)
    /// Emitted when ≥1 record was held in the schema-skew queue during a
    /// pull cycle (future-schema records), or when the queue is non-empty
    /// after enable-time replay (records waiting for a further schema bump).
    /// count: total entries held/remaining across all schema versions.
    /// SPEC: B-3, B-10. Rust twin: SyncEvent::RecordsHeldForMigration.
    case recordsHeldForMigration(count: Int)
    /// A CloudKit silent-push notification arrived for this engine's zone
    /// and the engine responded by nudging the poll scheduler. Emitted
    /// before the pull that follows nudge(). CloudKit-only: never emitted
    /// by NoSyncEngine or FederationSyncEngine.
    case remoteWakeReceived
}

public enum SyncState: Sendable {
    case disabled
    case enabled(zone: String, lastPushAt: Date?, lastPullAt: Date?)
    case syncing(direction: SyncDirection)
    case error(SyncError, retryAt: Date?)
}
```

**Rust:** (timestamps are Unix epoch seconds, not `Date`)

```rust
pub struct SyncReceipt { pub pushed: usize, pub pulled: usize,
                         pub conflicts: usize, pub timestamp_secs: i64 }
impl SyncReceipt {
    pub const fn empty() -> Self;
    pub fn now(pushed: usize, pulled: usize, conflicts: usize) -> Self;
}

pub enum SyncEvent {
    RemoteChangesApplied { count: usize },
    PushCompleted { receipt: SyncReceipt },
    PeerConnected { identity: String },
    PeerDisconnected { identity: String, reason: String },
    Error(SyncError),
    /// Records held in the schema-skew queue.
    /// Swift twin: SyncEvent.recordsHeldForMigration(count:). SPEC B-3, B-10.
    RecordsHeldForMigration { count: usize },
    /// Vocabulary-parity arm for CloudKit remote-wake. Never constructed
    /// on the Rust side (CloudKit is Swift-only per § 7 Exempt).
    RemoteWakeReceived,
}

pub enum SyncState {
    Disabled,
    Enabled { zone: String, last_push_secs: Option<i64>, last_pull_secs: Option<i64> },
    Syncing { direction: SyncDirection },
    Errored { error: SyncError, retry_at_secs: Option<i64> },
}
```

### `SyncRecord` and the `TypedValue` boxing

The wire unit and its discriminated value encoding (SPEC § 5, B-5).

**Swift:**

```swift
public enum SyncEventKind: String, Sendable, Codable {
    case insert, update, delete
    public init(from event: StorageEvent)
    public var asStorageEvent: StorageEvent { get }
}

public struct PackedHLC: Sendable, Codable, Hashable {
    public let physicalTime: Int64
    public let logicalCount: Int32
    public let nodeID: Int32
    public init(_ hlc: HLC)
    public var asHLC: HLC { get }
}

public struct FingerprintWire: Sendable, Codable, Hashable {
    public let block0, block1, block2, block3: UInt64
    public init(_ fp: Fingerprint256)
    public var asFingerprint: Fingerprint256 { get }
}

public struct SyncValueBox: Sendable, Codable {
    public let kind: String
    public let payload: Payload
    public enum Payload: Sendable, Codable {
        case null, bool(Bool), int(Int64), bitmap(Int64), float(Double)
        case text(String), bytes(Data), uuid(UUID), timestamp(Date)
        case hlc(PackedHLC), fingerprint(FingerprintWire), array([SyncValueBox])
    }
    public init(_ v: TypedValue)
    public var asTypedValue: TypedValue { get }
}

public struct SyncValueMap: Sendable, Codable {
    public let entries: [String: SyncValueBox]
    public init(_ raw: [String: TypedValue])
    public var asTypedValues: [String: TypedValue] { get }
}

/// Per-column HLC map for fieldLevelLWW conflict policy (B-8).
/// Wire shape: {"entries": {"colName": PackedHLC, ...}}
/// Matches Rust ColumnHLCMap { entries: BTreeMap<String, PackedHLC> }.
public struct ColumnHLCMap: Sendable, Codable, Equatable {
    public var entries: [String: PackedHLC]
    public init(entries: [String: PackedHLC] = [:])
    /// Merge keeping highest HLC per column. Commutative.
    public func merge(with other: ColumnHLCMap) -> ColumnHLCMap
    /// Stamp all given keys with hlc. Used at outbox observe time.
    public static func stampAll(keys: some Sequence<String>, hlc: PackedHLC) -> ColumnHLCMap
    public var isEmpty: Bool { get }
}

/// Comparable conformance for PackedHLC: (physicalTime, logicalCount, nodeID) lexicographic.
/// Parity: Rust PackedHLC derives PartialOrd on the same field order.
extension PackedHLC: Comparable { /* < operator */ }

public struct SyncRecord: Sendable, Codable {
    public let table: String
    public let event: SyncEventKind
    public let rowKey: UUID
    public let values: SyncValueMap?
    public let hlc: PackedHLC
    public let schemaVersion: Int
    public let kitID: String
    /// `true` when this record is a delete tombstone: the receiver persists
    /// the delete HLC in its side table after hard-deleting the row (B-9).
    /// Nil when not a tombstone — omitted from JSON encoding.
    public let syncDeleted: Bool?
    /// Per-column HLC map for fieldLevelLWW tables (B-8). Nil for row-grain
    /// LWW tables — omitted from JSON encoding (encodeIfPresent).
    public let columnHLCs: ColumnHLCMap?
    public init(table: String, event: SyncEventKind, rowKey: UUID,
                values: SyncValueMap?, hlc: PackedHLC, schemaVersion: Int, kitID: String,
                syncDeleted: Bool? = nil, columnHLCs: ColumnHLCMap? = nil)
}
```

**Rust:** (`SyncValueBox` encodes as the same `{"kind":…,"payload":…}` JSON;
a timestamp payload is epoch seconds under the exact-text rule that follows
the block; the Rust `TypedValue::Timestamp` carries milliseconds, and the unit
rule after the block converts between the two)

```rust
pub enum SyncEventKind { Insert, Update, Delete }  // From<StorageEvent>, Into<StorageEvent>

pub struct PackedHLC { pub physical_time: i64, pub logical_count: i32, pub node_id: i32 }
// From<HLC> / Into<HLC>

pub struct FingerprintWire { pub block0: u64, pub block1: u64, pub block2: u64, pub block3: u64 }
// From<Fingerprint256> / Into<Fingerprint256>

// Serialize checks the array-nesting depth cap (3), then writes through a
// private serialization-only mirror enum carrying
// #[serde(tag = "kind", content = "payload", rename_all = "lowercase")], so the
// wire shape is exactly the derived one. Deserialize is hand-written over the
// raw JSON text: it reads `kind` and `payload` in either order, keeps the
// payload as raw text, applies the depth cap before visiting children, and
// judges a timestamp payload on that text (the rule below). Only the object
// form is accepted; the sequence form `["timestamp",1000]` is refused.
pub enum SyncValueBox {
    Null, Bool(bool), Int(i64), Bitmap(i64), Float(f64), Text(String),
    Blob(Vec<u8>), Uuid(Uuid), Timestamp(i64), Json(Vec<u8>),
    Hlc(PackedHLC), Fingerprint(FingerprintWire), Array(Vec<SyncValueBox>),
}  // From<TypedValue> (infallible, ms to s) / TryFrom<SyncValueBox> for TypedValue (Error = SyncError, s to ms)
impl SyncValueBox {
    /// Deepest array nesting level: 0 for a non-array, 1 for an array of scalars.
    pub fn array_nesting_depth(&self) -> u8;
}

pub struct SyncValueMap { pub entries: BTreeMap<String, SyncValueBox> }
impl SyncValueMap {
    /// Infallible. A `TypedValue::Timestamp` (milliseconds) is divided by 1000,
    /// truncating toward zero, at every depth.
    pub fn from_typed(raw: BTreeMap<String, TypedValue>) -> Self;
    /// Fallible. Refuses, with `SyncError::DecodingFailure`, any timestamp whose
    /// seconds value is outside -2^53..=2^53, at every depth; otherwise multiplies
    /// by 1000.
    pub fn into_typed(self) -> SyncResult<BTreeMap<String, TypedValue>>;
}

/// Per-column HLC map for fieldLevelLWW conflict policy (B-8).
/// Wire shape: {"entries": {"colName": PackedHLC, ...}} (BTreeMap = alphabetical key order).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct ColumnHLCMap {
    pub entries: BTreeMap<String, PackedHLC>,
}
impl ColumnHLCMap {
    pub fn new() -> Self;
    pub fn is_empty(&self) -> bool;
    /// Merge keeping highest HLC per column. Commutative.
    pub fn merge(&self, other: &ColumnHLCMap) -> ColumnHLCMap;
}

pub struct SyncRecord {
    pub table: String, pub event: SyncEventKind, pub row_key: Uuid,
    pub values: Option<SyncValueMap>, pub hlc: PackedHLC,
    pub schema_version: i32, pub kit_id: String,   // serde rename "kitID"
    /// Tombstone marker (B-9). serde: skip_serializing_if = "Option::is_none", default.
    pub sync_deleted: Option<bool>,
    /// Per-column HLC map for fieldLevelLWW tables (B-8). None for row-grain
    /// LWW tables. serde: skip_serializing_if = "Option::is_none", default.
    pub column_hlcs: Option<ColumnHLCMap>,
}
impl SyncRecord {
    pub fn new(table: impl Into<String>, event: SyncEventKind, row_key: Uuid,
               values: Option<SyncValueMap>, hlc: HLC, schema_version: i32,
               kit_id: impl Into<String>) -> Self;
    /// A delete tombstone: event Delete, no values, carrying the delete HLC so
    /// the receiver applies the LWW gate and persists the HLC after the delete.
    pub fn new_tombstone(table: impl Into<String>, row_key: Uuid, hlc: HLC,
                         schema_version: i32, kit_id: impl Into<String>) -> Self;
}
```

**Timestamp payload (both ports).** A `timestamp` payload is epoch seconds
written as a JSON number. Decode judges the number on the exact decimal value
of the literal as written, never on a float:

- The exponent as written (leading zeros do not count) must have a magnitude
  of at most 127. `0e400` is refused although its value is 0.
- The value must be an integer. `1000`, `1000.0`, `1e3`, `10e2` and `1000e-3`
  (which is 1) are accepted; `1000.5` is refused. Trailing zeros after the
  point are accepted at any length. There is no digit-count limit.
- The magnitude must not exceed 2^53 (9007199254740992).
- `-0` and `-0.0` read as 0.

This is SubstrateTypes' whole-number reader (SUBSTRATETYPES_SPEC § 5.15)
with the range -2^53 through 2^53; both ports decode the payload through
it, and ConvergenceKit keeps no reader of its own (ADR 0292). Status:
ConvergenceKit reads through its own copy (Swift `SyncWireJSON`) until the SubstrateTypes reader and ConvergenceKit's move onto it are on
develop.

Encode emits integer text only. Both ports refuse a magnitude above 2^53 at
encode; Swift also refuses a non-finite value, and a Swift `Date` encodes
truncated toward zero to whole seconds.

On the Swift wire path the rule is applied to the raw bytes by the
package-access `SyncWireJSON` before `JSONDecoder` runs. A direct
`JSONDecoder` decode of `SyncValueBox` skips that pass and applies only the
`Codable` read and the ±2^53 check.

**Timestamp units (Rust).** The Rust `TypedValue::Timestamp(i64)` carries
epoch milliseconds. `SyncValueBox::Timestamp(i64)` and its JSON payload carry
whole seconds. The conversions between them are:

- `From<TypedValue> for SyncValueBox` (and `SyncValueMap::from_typed`) is
  infallible. It divides milliseconds by 1000, truncating toward zero.
- `TryFrom<SyncValueBox> for TypedValue` (`Error = SyncError`) and
  `SyncValueMap::into_typed` (`SyncResult`) refuse a seconds value outside the
  inclusive range -2^53 to 2^53, on both signs, with
  `SyncError::DecodingFailure`. The check runs before the value is multiplied by
  1000, so an accepted value always fits `i64` milliseconds. Nothing is clamped,
  saturated, wrapped or replaced by a sentinel. Array and map entries are checked
  at every depth.

The wire rules above are unchanged: wire-decoded and programmatic values meet
the same range, and the exact-text rule for the JSON payload applies only to
wire text. Swift keeps `Date`, and the Swift signatures are unchanged.

### Backend types

The three backends and their backend-specific public surface.

**None: `NoSyncEngine`** (SPEC § 5, B-1):

```swift
public final class NoSyncEngine: SyncEngine, Sendable {
    public init()
}
```
```rust
pub struct NoSyncEngine { /* … */ }
impl NoSyncEngine { pub fn new() -> Self; }   // also Default
```

**CloudKit: `CloudKitSyncEngine`** (Apple-platform; SPEC § 5, B-6):

```swift
public final class CloudKitSyncEngine: SyncEngine, Sendable {
    /// Pass nil to resolve CKContainer.default() at enable() time.
    /// enablePolling: false (default) — polling does not auto-start; the
    /// host app or test drives push/pull manually. Pass true to start
    /// AdaptivePollScheduler on enable() (intended for production use only).
    public init(containerIdentifier: String? = nil, enablePolling: Bool = false)

    /// Same as above, plus the product-selected SecretSync digester injected
    /// into the SecretSync reconstruction and compare-and-swap path. The
    /// CloudKit target still performs no key custody or crypto.
    public init(containerIdentifier: String? = nil, enablePolling: Bool = false,
                secretSyncDigester: any SecretSyncDigesting)

    /// Attach-guaranteed variant of `subscribe()`: awaits the subscriber's
    /// attachment, so every event emitted after it returns is delivered.
    /// `subscribe()` keeps its non-async protocol shape.
    public func subscribeAttached() async -> AsyncStream<SyncEvent>

    // SecretSync control-store surface (Swift-only; see "Supporting public types").
    public func appendSecretSyncStagedPolicy(_ entry: SecretPolicyStoreEntry) async throws
    public func advanceSecretSyncPolicy(_ precondition: SecretPolicyAdvancePrecondition)
        async throws -> SecretPolicyAdvanceResult
    public func cancelSecretSyncRecoveryPolicyAdvance(_ precondition: SecretPolicyAdvancePrecondition)
        async throws -> SecretRecoveryAdvanceCancellationResult
    /// Reads the exact current transport head without treating it as authority.
    public func secretSyncPolicyHead(for scopeID: SecretScopeID) async throws -> SecretPolicyStoreHead?
    /// Resolves normal-path freshness from an explicit protected or peer source.
    public func secretSyncNormalPathCommitment(for scopeID: SecretScopeID,
        authority: SecretSyncFreshnessAuthority) async throws -> SecretBootstrapFreshnessCommitment
    /// Carries a non-authoritative CloudKit-current candidate toward recovery custody.
    public func secretSyncRecoveryTransportCandidate(for scopeID: SecretScopeID)
        async throws -> SecretSyncRecoveryTransportCandidate

    // Host-app accelerator surface.
    // Correctness does NOT depend on nudge delivery; the engine is always
    // sound under polling alone (SPEC B-11). These entry points are for
    // host apps that hold APNs entitlements and want to reduce inbound
    // latency.

    /// Nudge the engine to run a pull cycle immediately, bypassing the
    /// current idle-cadence timer. If a scheduler is running, delegates
    /// to it (interrupt sleep + pull). If no scheduler is running
    /// (enablePolling: false), fires a one-shot pull directly.
    public func nudge() async

    /// Register a `CKRecordZoneSubscription` for the engine's sync zone.
    ///
    /// Idempotent: the subscription ID is derived from the zone name
    /// ("ck-zone-wake-<zoneIdentifier>") so CloudKit deduplicates on
    /// repeated saves. Safe to call on every app launch without tracking
    /// whether the subscription was already registered.
    ///
    /// Routes through the `CloudKitDatabaseProtocol` seam (no `CKDatabase`
    /// argument needed; the seam resolves the correct database internally).
    ///
    /// Host-app responsibilities before calling:
    /// 1. Declare the `com.apple.developer.icloud-services` → CloudKit entitlement.
    /// 2. Call `UIApplication.registerForRemoteNotifications()` (or AppKit equivalent).
    /// 3. Forward notification payloads via `handleRemoteNotification(userInfo:)`.
    public func registerZoneSubscription() async throws

    /// Remove the zone subscription for this engine's zone.
    /// Safe to call even if no subscription is currently registered.
    public func deregisterZoneSubscription() async throws

    /// Process a remote-notification `userInfo` dict from the host app's
    /// `application(_:didReceiveRemoteNotification:fetchCompletionHandler:)`.
    ///
    /// Returns `true` if the notification was a CloudKit zone-change event
    /// for this engine's zone (emits `SyncEvent.remoteWakeReceived` and
    /// calls `nudge()`); `false` if unrelated (wrong zone, unparseable,
    /// or engine not enabled). A `false` return is not an error — it means
    /// the notification was not for this engine.
    ///
    /// Call pattern:
    /// ```swift
    /// func application(_ app: UIApplication,
    ///                  didReceiveRemoteNotification userInfo: [AnyHashable: Any],
    ///                  fetchCompletionHandler handler: @escaping (UIBackgroundFetchResult) -> Void) {
    ///     Task {
    ///         let consumed = await engine.handleRemoteNotification(userInfo: userInfo)
    ///         handler(consumed ? .newData : .noData)
    ///     }
    /// }
    /// ```
    public func handleRemoteNotification(userInfo: [AnyHashable: Any]) async -> Bool
}

public enum CKRecordMapping {
    public static func recordType(kitID: String, table: String) -> String   // "kitID_table"
    public static func recordID(rowKey: UUID, zone: CKRecordZone.ID) -> CKRecord.ID
    /// Table-scoped record ID: record name "<kitID>_<table>/<UUID>".
    public static func scopedRecordID(rowKey: UUID, table: String, kitID: String,
        zone: CKRecordZone.ID) -> CKRecord.ID
    /// Row key from a record name: accepts a bare UUID name or the scoped
    /// "<kitID>_<table>/<UUID>" form for this table; nil otherwise.
    public static func rowKey(recordName: String, table: String, kitID: String) -> UUID?
    /// Typed tombstone CKRecord for a delete; carries the delete HLC so the
    /// receiver applies the LWW gate and routes it to the right table.
    public static func tombstoneRecord(rowKey: UUID, table: String, kitID: String,
        deleteHLC: HLC, schemaVersion: Int, zone: CKRecordZone.ID,
        representation: HLCWireRepresentation = .legacyPacked,
        tableScopedRecordIDs: Bool = false) -> CKRecord
    /// Writes `moot_sync_column_hlcs` for every present map, including empty.
    public static func record(from values: [String: TypedValue], table: String,
        rowKey: UUID, hlc: HLC, schemaVersion: Int, kitID: String,
        zone: CKRecordZone.ID,
        columnHLCs: ColumnHLCMap? = nil,          // fieldLevelLWW: moot_sync_column_hlcs
        encryptedColumns: Set<String> = [],       // routed through encryptedValues
        representation: HLCWireRepresentation = .legacyPacked,
        tableScopedRecordIDs: Bool = false) throws -> CKRecord
    /// Strict per representation: `.fullWidthV2` requires 16-byte HLC data,
    /// `.legacyPacked` the packed Int64; a mismatch fails with decodingFailure.
    /// A malformed present column-HLC map also throws decodingFailure.
    public static func decode(_ record: CKRecord,
        representation: HLCWireRepresentation = .legacyPacked) throws -> DecodedRecord
}

// SecretSync record mapping (public extension of CKRecordMapping):
//   secretSyncRecord(_:) / decodeSecretSyncImmutableRecord(_:digester:) /
//   validateSecretSyncImmutableIdempotency(existing:retry:digester:) /
//   secretSyncScopeHeadRecord(_:) / decodeSecretSyncScopeHead(_:) /
//   applyingSecretSyncScopeHead(_:to:)
// They map SecretSyncCloudKitImmutableRecord and SecretSyncCloudKitScopeHead
// to and from CKRecord; a head update is applied to the fetched record so its
// server change tag stays the compare-and-swap token.

/// Sync metadata extracted from the `moot_sync_*` reserved fields of a CKRecord.
/// Carried separately from `values` so `values` remains clean (no `moot_sync_*` keys)
/// while the engine retains what it needs for conflict resolution and HLC
/// persistence.
public struct SyncMeta: Sendable {
    public let hlc: HLC
    public let schemaVersion: Int
    public let kitID: String
}

/// Decoded CKRecord: app-data values plus sync metadata. `hlc`, `schemaVersion`,
/// and `kitID` are computed convenience accessors backed by `syncMeta`.
public struct DecodedRecord: Sendable {
    public let table: String
    public let rowKey: UUID
    /// App-data values. Contains no `moot_sync_*` keys.
    public let values: [String: TypedValue]
    /// Sync metadata extracted during decode.
    public let syncMeta: SyncMeta
    /// True when the record carries `moot_sync_deleted == 1`; routes it to the
    /// tombstone apply path. Default false.
    public var isTombstone: Bool
    /// Per-column HLC map decoded from `moot_sync_column_hlcs` (B-8); nil when
    /// omitted, non-nil for a present map including an empty one.
    public var columnHLCs: ColumnHLCMap?
    public init(table: String, rowKey: UUID, values: [String: TypedValue],
                syncMeta: SyncMeta, isTombstone: Bool = false,
                columnHLCs: ColumnHLCMap? = nil)
    /// Convenience: `syncMeta.hlc`
    public var hlc: HLC { syncMeta.hlc }
    /// Convenience: `syncMeta.schemaVersion`
    public var schemaVersion: Int { syncMeta.schemaVersion }
    /// Convenience: `syncMeta.kitID`
    public var kitID: String { syncMeta.kitID }
}
```

**Federation: `FederationSyncEngine`** (SPEC § 5, B-7; § 4 I-7, I-8):

```swift
public final class FederationSyncEngine: SyncEngine, Sendable {
    /// - Parameter relay: shared transport for all send/drain operations.
    ///   For in-process tests, two engines must share the same relay instance.
    ///   Defaults to a private `FederationRelay` (single-engine or stub tests).
    public init(relay: any Relay = FederationRelay())

    /// Signed pairing handshake. Both sides verify each other's Ed25519
    /// signatures over canonical proposal bytes. Throws `authenticationFailed`
    /// if either signature fails or the accepter echoes a different family.
    /// On success each side persists the peer to `_fed_peers` when it holds its
    /// storage: once enabled, or while its `enable` is running past the identity
    /// load. An engine whose `enable` failed holds no storage, so its side of
    /// the pairing stays in memory (SPEC B-12). The `_fed_peers` write comes
    /// before the peer is registered; a failed write throws the storage error,
    /// with nothing registered and no `peerConnected` (SPEC B-7; R-308). One call pairs both engines. Pairing is in-process: both engines must have been built
    /// on the same relay instance passed to `init(relay:)`.
    public func pair(with peer: FederationSyncEngine, family: HyperplaneFamilySpec) async throws

    /// Accepter leg of the pairing handshake. Verifies the proposer's signature,
    /// persists the proposer, and returns a signed `PairingAcceptance`.
    /// Called by `pair(with:family:)` internally; also the entry point for
    /// relay-based pairing (extension).
    public func acceptPairingProposal(
        _ proposal: PairingProposal,
        proposerSignature: Data
    ) async throws -> PairingAcceptance

    public var identity: LocalIdentity { get async }
}

// Transport abstraction (hosted-sync hook): the engine pairs over `any
// Relay`, so a hosted HTTPS/gRPC SyncServer relay drops in with no engine
// change. `FederationRelay` is the in-process implementation (local + tests);
// `HostedRelay` is the HTTPS conformer and `LANRelay` the identity-pinned TLS
// conformer for the local network (both injected via `init(relay:)`).
public protocol Relay: Sendable {
    /// Deliver `message` to `recipient`'s inbox. Throws on transport failure
    /// (e.g. `SyncError.transportFailure`); the durable outbox retains the
    /// record for retry. In-process `FederationRelay` never throws.
    func send(to recipient: Data, message: SignedEnvelope) throws
    func drain(for recipient: Data) -> [SignedEnvelope]
}

public final class FederationRelay: Relay, @unchecked Sendable {
    public init()
    public func send(to recipient: Data, message: SignedEnvelope) throws
    public func drain(for recipient: Data) -> [SignedEnvelope]
}

/// Discriminator for the opaque payload carried by `SignedEnvelope`.
/// `syncRecordBatch` (0x01) is the only v1.0 sync payload.
/// 0x02 is reserved for a future field-write-event batch payload.
/// Pairing payload kinds (0x10, 0x11) are extension points for
/// relay-based handshake transport; silently ignored by `pull()` in v1.0.
public enum PayloadKind: UInt8, Sendable, Codable, Hashable {
    case syncRecordBatch   = 0x01
    case pairingProposal   = 0x10
    case pairingAcceptance = 0x11
}

/// Build the canonical deterministic byte sequence that `SignedEnvelope.signature`
/// covers. Byte-identical to Rust `envelope_signing_bytes`. Layout: see comment
/// in `envelopeSigningBytes.swift`.
public func envelopeSigningBytes(
    senderPublicKey: Data, payloadKind: PayloadKind,
    payload: Data, hlc: PackedHLC
) -> Data

public struct SignedEnvelope: Sendable, Codable {
    public let senderPublicKey: Data
    public let payloadKind: PayloadKind  // discriminator for opaque payload
    public let payload: Data             // opaque batch bytes (JSON [SyncRecord] for .syncRecordBatch)
    public let signature: Data           // Ed25519 over envelopeSigningBytes(...), not raw payload
    public let hlc: PackedHLC            // batch-level HLC, minted per push from the engine's shared generator
    public init(senderPublicKey: Data, payloadKind: PayloadKind, payload: Data,
                signature: Data, hlc: PackedHLC)
}

public struct PeerIdentity: Sendable, Hashable {
    public let publicKey: Data          // 32 bytes Ed25519
    public init(publicKey: Data)
}

public struct LocalIdentity: Sendable {
    public let privateKey: Curve25519.Signing.PrivateKey
    public let publicKey: Data
    public init()
    public init(privateKeyBytes: Data) throws
    public func sign(_ data: Data) throws -> Data
}

public enum FederationSignature {
    public static func verify(_ signature: Data, of data: Data, by peerPublicKey: Data) -> Bool
}

public struct HyperplaneFamilySpec: Sendable, Codable, Hashable {
    public let seed: UInt64
    public let dimension: Int           // default 256; a u32 on the wire
    public init(seed: UInt64, dimension: Int = 256)
    // Decoding refuses a dimension outside 0...4294967295 (DecodingError.dataCorrupted),
    // as Rust's u32 field does. A directly constructed spec may hold any Int;
    // proposalSigningBytes keeps its low 32 bits and never traps.
}

public struct PairingProposal: Sendable, Codable {
    public let proposerPublicKey: Data
    public let proposedFamily: HyperplaneFamilySpec
    public let nonce: Data
    public init(proposerPublicKey: Data, proposedFamily: HyperplaneFamilySpec, nonce: Data)
}

public struct PairingAcceptance: Sendable, Codable {
    public let accepterPublicKey: Data
    public let acceptedFamily: HyperplaneFamilySpec
    public let signatureOfProposal: Data
    public init(accepterPublicKey: Data, acceptedFamily: HyperplaneFamilySpec,
                signatureOfProposal: Data)
}
```
```rust
pub struct FederationSyncEngine { /* … */ }
impl FederationSyncEngine {
    pub fn new(identity: Arc<LocalIdentity>, relay: Arc<dyn Relay>) -> Self;
    pub fn peer_identity(&self) -> &PeerIdentity;
    /// Explicit outbox entry point for direct-record callers. `enable` also
    /// subscribes the storage observer and auto-populates the outbox on every
    /// observed write — parity with the Swift port (SPEC § 5, B-7). Like the
    /// observer, it appends nothing for a key the expunge fence names (SPEC B-19);
    /// a fence read error is returned to the caller as an append error is.
    pub fn enqueue(&mut self, record: SyncRecord) -> SyncResult<()>;
    /// Signed pairing handshake with `peer`: signs a proposal, has the peer
    /// verify it and countersign through `accept_pairing_proposal`, verifies
    /// the acceptance and the echoed family, then persists the peer to
    /// `_fed_peers` when enabled (after a failed `enable` the engine holds no
    /// storage and persists nothing) and registers it on THIS side only. The relay
    /// is shared at construction, so there is no relay argument. Both engines
    /// must call `pair` on each other (Swift's `pair(with:family:)` registers
    /// both sides in one call). Failure → `AuthenticationFailed`, nothing registered.
    /// A failed `_fed_peers` write → `TransportFailure`, with nothing registered
    /// and no `PeerConnected` (Swift's `pair(with:family:)` throws the storage
    /// error at the same point; R-308).
    pub fn pair(&mut self, peer: &FederationSyncEngine,
                family: HyperplaneFamilySpec) -> SyncResult<()>;
    /// Accepter leg: verifies the proposer's Ed25519 signature over
    /// `proposal_signing_bytes(proposal)` and returns an acceptance signed with
    /// this engine's key. Does not register the proposer.
    pub fn accept_pairing_proposal(&self, proposal: &PairingProposal,
                                   proposer_signature: &[u8]) -> SyncResult<PairingAcceptance>;
}

/// Load the estate's persistent Ed25519 identity from `_fed_identity`, or mint
/// and persist a fresh one. Ensures the federation side tables first.
/// A version refusal at that ensure is SchemaUpgradeRequired or SchemaNewerThanBuild
/// (SPEC § 6); any other storage failure is TransportFailure { detail }.
/// Status: develop still returns Result<LocalIdentity, String>; ConvergenceKit's zone
/// has this form (ADR 0299, breaking).
pub fn load_or_mint_identity(storage: &dyn Storage) -> Result<LocalIdentity, SyncError>;

/// Tombstone GC parameters, mirroring Swift `SyncTombstone.gcRetentionSeconds`
/// and `TombstoneGCSchedule.gcIntervalMs`.
pub const TOMBSTONE_GC_RETENTION_SECS: i64 = 7_776_000;   // 90 days
pub const TOMBSTONE_GC_INTERVAL_MS: i64 = 86_400_000;     // 24 h

// Transport abstraction (hosted-sync hook): the engine holds `Arc<dyn
// Relay>`, so a hosted SyncServer relay drops in with no engine change.
// `FederationRelay` is the in-process implementation (local + tests).
pub trait Relay: Send + Sync {
    fn register(&self, identity: PeerIdentity) -> std::sync::mpsc::Receiver<SignedEnvelope>;
    fn broadcast(&self, from: &PeerIdentity, envelope: SignedEnvelope);
    /// Deliver to one specific peer (by public key). Used by `push` to route
    /// envelopes only to explicitly paired peers rather than broadcasting to
    /// all relay participants. `Err` on transport failure, so `push` retains the
    /// record in the durable outbox; the in-process `FederationRelay` never errs.
    fn send_to(&self, from: &PeerIdentity, to_public_key: &[u8; 32],
               envelope: SignedEnvelope) -> Result<(), String>;
}

pub struct FederationRelay { /* … */ }                         // also Default
impl FederationRelay {
    pub fn new() -> Self;
}
impl Relay for FederationRelay {
    fn register(&self, identity: PeerIdentity) -> std::sync::mpsc::Receiver<SignedEnvelope>;
    fn broadcast(&self, from: &PeerIdentity, envelope: SignedEnvelope);
    fn send_to(&self, from: &PeerIdentity, to_public_key: &[u8; 32],
               envelope: SignedEnvelope) -> Result<(), String>;
}

/// Discriminator for the opaque payload carried by `SignedEnvelope`.
/// `SyncRecordBatch` (0x01) is the only v1.0 data payload; 0x02 is reserved
/// for a future field-write-event batch. The pairing kinds (0x10, 0x11) are
/// extension points for relay-based pairing, ignored by `pull()` in v1.0.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum PayloadKind { SyncRecordBatch = 0x01, PairingProposal = 0x10, PairingAcceptance = 0x11 }

/// Build the canonical deterministic byte sequence that `SignedEnvelope.signature`
/// covers. Byte-identical to Swift `envelopeSigningBytes`. Layout: see comment
/// in `federation/envelope_signing_bytes.rs`.
pub fn envelope_signing_bytes(
    sender_public_key: &[u8; 32], payload_kind: PayloadKind,
    payload: &[u8], hlc: &PackedHLC,
) -> Vec<u8>;

pub struct SignedEnvelope {
    pub sender_public_key: [u8; 32],
    pub payload_kind: PayloadKind,   // discriminator for opaque payload
    pub payload: Vec<u8>,            // opaque batch bytes (JSON [SyncRecord] for SyncRecordBatch)
    pub signature: [u8; 64],         // Ed25519 over envelope_signing_bytes(...), not raw payload
    pub hlc: PackedHLC,              // batch-level HLC, minted per push from the engine's shared generator
}

pub struct PeerIdentity { pub public_key: [u8; 32] }
impl PeerIdentity { pub fn new(public_key: [u8; 32]) -> Self; }

pub struct LocalIdentity { /* Ed25519 signing key */ }
impl LocalIdentity {
    pub fn generate() -> Self;
    pub fn from_secret(secret: [u8; 32]) -> Self;
    pub fn public_key_bytes(&self) -> [u8; 32];
    pub fn secret_bytes(&self) -> [u8; 32];
    pub fn sign(&self, data: &[u8]) -> [u8; 64];
}

pub fn verify_signature(signature: &[u8], data: &[u8], peer_public_key: &[u8]) -> bool;

/// A peer that has been explicitly paired via `pair()`. Re-exported from
/// `federation.rs` via `pub use federation::*`. The engine only pushes when
/// at least one `PairedPeer` exists; `push` returns an empty receipt when
/// `paired_peers` is empty. No Swift public counterpart — the Swift analog
/// (`FederationStateActor.PairedPeer`) is an internal actor-nested type.
#[derive(Debug, Clone)]
pub struct PairedPeer {
    pub public_key: [u8; 32],
    pub family: HyperplaneFamilySpec,
}

pub struct HyperplaneFamilySpec { pub seed: u64, pub dimension: u32 }
impl HyperplaneFamilySpec {
    pub fn new(seed: u64) -> Self;                       // dimension = 256
    pub fn with_dimension(seed: u64, dimension: u32) -> Self;
}

pub struct PairingProposal {
    pub proposer_public_key: Vec<u8>,
    pub proposed_family: HyperplaneFamilySpec,
    pub nonce: Vec<u8>,
}
pub struct PairingAcceptance {
    pub accepter_public_key: Vec<u8>,
    pub accepted_family: HyperplaneFamilySpec,
    pub signature_of_proposal: Vec<u8>,
}
pub fn proposal_signing_bytes(proposal: &PairingProposal) -> Vec<u8>;
```

### Supporting public types

The rest of the public surface, grouped by target and file. Each purpose
line is taken from the symbol's documentation comment. "Port" says whether
a Rust twin exists. The engines use these types internally; a consumer
normally needs only the types above.

#### ConvergenceKit core

| Symbol | File | Port | Purpose |
|---|---|---|---|
| `SyncRowIdentity` (`primaryKey(_:rowKey:)`, `predicate(table:column:rowKey:)`, `predicate(table:column:rowKey:primaryKey:)`) | `SyncRowIdentity.swift` | Swift-only (Rust has a private equivalent) | The transport UUID identifies a row; the payload keeps the table's own primary-key type. The `primaryKey:` predicate also matches a non-UUID text payload key; UUID values and 36-byte hyphenated UUID text leave it unchanged. Body-free tombstones retain the UUID/text predicate and do not delete non-UUID TEXT keys (SPEC B-17). |
| `HLCWireRepresentation` (`legacyPacked`, `fullWidthV2`) | `HLCWireRepresentation.swift` | Swift-only | Local CloudKit encoding directive for HLC fields in CKRecords. `legacyPacked` (default) is the packed `Int64` (48-bit physical, 12-bit logical, 4-bit node); `fullWidthV2` is the lossless 16-byte `HLC.wireBytes`. Never transmitted; the federation and JSON wire form is always full width. |
| `OutboundDecision`, `SyncManifest.outboundDecision(for:)` | `OutboundDecision.swift`, `SyncManifest+OutboundDecision.swift` | both (Rust: `outbound_authorization::OutboundDecision`, `SyncManifest::outbound_decision`) | Never-throwing observe-time verdict: send (possibly as the retraction a denied update becomes), withhold (a denied insert), or withhold after an authorizer error. |
| `AppliedBatch` | `AppliedBatch.swift` | both | Summary of one applied inbound batch passed to the post-apply hook: `storage`, `appliedByTable`, `deletedByTable`. |
| `Projection` (`outboundStrip`, `isAllExcluded`, `isStormKill`) | `Projection.swift` | Swift-only | Pure column-projection helpers for `excludedColumns` at the sync boundary, used by both backends. |
| `SyncTombstone` (`deletedFieldKey`, `gcRetentionSeconds` = 90 days) | `SyncTombstone.swift` | Swift-only (Rust: `TOMBSTONE_GC_RETENTION_SECS`) | Shared tombstone key and GC retention. Retention must stay strictly greater than the 30-day slot inactivity window. |
| `TombstoneGC` (`compact(...)`) | `TombstoneGC.swift` | Swift-only | Compacts tombstone HLC entries older than the retention window from a sync side table (`_ck_sync_meta` or `_fed_sync_meta`). Precondition: the side schema that declares the table has been ensured on the same storage instance (SPEC B-12). |
| `TombstoneGCSchedule` (`gcIntervalMs` = 24 h) | `Loop/TombstoneGCSchedule.swift` | Swift-only (Rust: `TOMBSTONE_GC_INTERVAL_MS`) | How often the convergence loop runs tombstone GC. |
| `CKSideSchema` (`ensure(storage:)` and the table-name constants, including `outboundFenceTable` = `"_ck_outbound_fence"`, added at version 11) | `CKSideSchema.swift` | Swift-only | The one consolidated `_ck_*` side-table schema. `ensure` is idempotent, additive and schema-only: it never fills a NULL `sync_hlc_wire`. |
| `FieldLWWMerge` (`merge(incomingValues:incomingColumnHLCs:incomingRowHLC:localColumnHLCs:)`, `tombstoneWins(...)`) | `FieldLWW/FieldLWWMerge.swift` | Swift-only (Rust keeps the logic inside `federation/`) | Pure `fieldLevelLWW` merge: `incomingColumnHLCs: ColumnHLCMap?` is nil for row-grain metadata; a present map, empty included, uses column-grain rules (SPEC B-8, S-306). With a present map, a locally stamped column without an incoming entry is not applied; an unstamped local column is applied, and only incoming map entries are stamped. The held row is read inside the apply transaction; an absent row's leftover column stamps must be cleared before creation. Also decides whether a tombstone beats every local column HLC. |
| `ColumnHLCStore` (`readAll(from:sideTable:tableName:primaryKey:)`, `writeAll`, `clearAll`, with transactional overloads) | `FieldLWW/ColumnHLCStore.swift` | Swift-only (Rust keeps equivalent operations inside `federation/`) | Per-column HLC side-table CRUD. The public `readAll(from transaction: any StorageTransaction, sideTable: String, tableName: String, primaryKey: UUID) async throws -> ColumnHLCMap` reads inside the caller's transaction. Precondition: the side schema that declares the table has been ensured on the same storage instance (SPEC B-12). |
| `OutboxEntry` | `Outbox/OutboxEntry.swift` | Swift-only | One pending outbound row mutation in `_ck_outbox`. |
| `OutboundFenceStore` (`fenceEntries(tableName:rowKeys:in:sideTable:)`) | `OutboundFenceStore.swift` | Swift-only (Rust twin: `fed_outbound_fence_entries`) | Writes the expunge fence (SPEC B-19) for application table `tableName` and each of `rowKeys`, inside the caller's transaction. `@discardableResult ... async throws -> Int` returns the number of logical keys newly fenced. `sideTable` is `CKSideSchema.outboundFenceTable` (`"_ck_outbound_fence"`) or `FederationSyncEngine.outboundFenceTable` (`"_fed_outbound_fence"`). A key matches in either stored spelling and is stored in canonical lowercase; an empty list returns 0 with no storage operation; writes are sync-tagged in chunks, each statement binding at most 900 values including the table name; every storage error propagates. Precondition: the owning side schema has been ensured on the same storage instance; the store never ensures, probes or drops (SPEC B-12). Fence rows are never removed (SPEC B-19). |
| `OutboxStore` (`append`, `readBatch`, `confirm`, `park`, `incrementRetryCount`, `parkedEntries`, `deleteMatchingParked`, `deleteMatchingOlderThan`, `deleteEntries(tableName:rowKeys:in:)`, `drainLeftovers`, `remintAll`) | `Outbox/OutboxStore.swift` | Swift-only | Durable outbox operations. `append` coalesces per `(table, rowKey)`, newest HLC wins; parked entries are excluded from push batches. `deleteMatchingOlderThan(tableName: String, rowKey: String, hlc: HLC, from storage: any Storage) async throws -> Int` removes matching entries with a strictly older HLC, parked or active, sums the actual deleted-row counts and propagates every query or delete error unchanged. It opens no independent transaction: CloudKit uses a package row-store overload on the caller's apply transaction, so a purge error rolls back the apply and all its older-than deletions and fails the pull before cursor assignment or persistence (SPEC B-12, R-310). A direct storage-based call can leave earlier deletes committed when a later statement fails. `deleteMatchingParked` retains best-effort per-entry deletes: its return value counts matched entries with a decodable UUID whose deletion was attempted, including failed deletions, not actual removals; its query error propagates. Both `append` overloads (inside a caller's transaction and storage-based) read the expunge fence in the same transaction and append nothing for a fenced key; `remintAll` does the same for each re-minted key (SPEC B-19). `remintAll` throws `SyncError.hlcCounterExhausted` when the HLC generator refuses a mint (R-295): earlier entries stay re-minted and later ones untouched, and the caller does not persist the new identity, so the next `enable` detects the supersession again. `@discardableResult deleteEntries(tableName: String, rowKeys: [UUID], in transaction: any StorageTransaction) async throws -> Int` deletes every `_ck_outbox` entry, active or parked, of application table `tableName` whose row key is one of `rowKeys`, inside the caller's transaction, and returns the count removed; a key matches in either stored spelling, duplicate keys are ignored, an empty list returns 0 with no storage operation, deletes are sync-tagged in chunks, each statement binding at most 900 row-key values plus the one table-name value (901 bound values), and every storage error propagates (SPEC B-11). Precondition: `CKSideSchema.ensure(storage:)` has run on the same storage instance; the store does not ensure for itself (SPEC B-12). The Swift Federation engine, which does not ensure the CloudKit side schema, calls `deleteMatchingParked` on a tombstone apply, or, for a `lastWriterWinsByHLC` delete below a stored tombstone stamp, the package overload `deleteMatchingParked(tableName:rowKey:olderThan:from:)`, which removes only parked entries strictly older than the bound (undecodable, equal or newer kept; per-entry deletes best-effort, query errors propagate). It does either only after it has attached `CKSideSchema`'s declaration read-only on the instance with `openExisting(schema:)`; where the CloudKit ledger version is 0 or cannot be attached it skips the call, and every other error from the version read, the attach or the purge query propagates (SPEC B-9, B-12). |
| `PendingSkewQueue` (`enqueue(_:to:sideTable:now:)`, `entryID(for:)`, `deleteMatchingOlderThan`, `deleteEntries(tableName:rowKeys:in:sideTable:)`, `evictIfNeeded`) | `SkewQueue/PendingSkewQueue.swift` | Swift-only | Durable hold for records from a newer schema (`_ck_pending_skew`, `_fed_pending_skew`). `enqueue` takes the pull cycle's `now` and stores it as `received_at`. `entryID(for:)` returns the record's derived entry id: FNV-1a-128 over table, row key and HLC, as a UUID version 8. The Rust port derives the same id in its private `federation/fed_skew_entry_id.rs` twin. A re-delivered record upserts its entry. Eviction runs in `(received_at, id)` order. `@discardableResult deleteEntries(tableName: String, rowKeys: [UUID], in transaction: any StorageTransaction, sideTable: String) async throws -> Int` deletes every entry in `sideTable` of application table `tableName` whose row key is one of `rowKeys`, whatever its HLC, inside the caller's transaction, and returns the count removed; one key can drop several entries, and the shared drop rules apply (SPEC B-10, B-11). The Rust twin for `_fed_pending_skew` is `fed_pending_skew_delete_entries`. Precondition: the side schema that declares the target queue table has been ensured on the same storage instance (SPEC B-12). |
| `SkewReplay` (`drainReady`, `deleteApplied`, `countHeld`) | `SkewQueue/SkewReplay.swift` | Swift-only | Reads held entries whose schema now matches. The engine deletes an entry after a successful apply, or when the storage refuses the write that applies it with `StorageError.constraintViolation` (tombstone or upsert); any other failure, including a read failure during the apply or any CloudKit required older-than outbox purge failure, leaves it queued. A purge constraint refusal is not an applying-write refusal (SPEC B-12). Both ports meet this: an engine's apply reports a read error as a transport failure (`SyncError.transportFailure`), never as a storage refusal (SPEC B-12). An entry whose table the manifest does not declare is skipped and stays queued (SPEC B-10). `drainReady` and `countHeld` propagate a read error; an unreadable queue is never read as empty. Precondition: the side schema that declares the queue table has been ensured on the same storage instance (SPEC B-12). |
| `DeviceIdentity` | `DeviceRegistry/DeviceIdentity.swift` | Swift-only | This device's persistent sync identity for an estate: `deviceUUID`, `slot`, `epoch`, `claimedAt`. |
| `DeviceIdentityStore` (`ensureSchema`, `load`, `save`, `loadOrMint(now:)`) | `DeviceRegistry/DeviceIdentityStore.swift` | Swift-only | Side-table manager for `_ck_device_identity`. `ensureSchema` runs `CKSideSchema.ensure(storage:)`. Precondition for `load`, `save` and `loadOrMint(now:)`: that ensure has run on the same storage instance (SPEC B-12). |
| `DeviceSlot` | `DeviceRegistry/DeviceSlot.swift` | Swift-only | One claimed entry in the 15-slot registry; slot 0 is reserved for pre-registry HLCs. |
| `SlotTable` (`claimSlot`, `evictionCandidate(now:)`, `verify(slot:epoch:)`) | `DeviceRegistry/SlotTable.swift` | Swift-only | Pure decision logic over a registry snapshot; all time comparisons take an injected `now`. |
| `ClaimDecision` (`alreadyOwned`, `freeSlot`, `evictionCandidate`, `exhausted`) | `DeviceRegistry/ClaimDecision.swift` | Swift-only | Outcome of `SlotTable.claimSlot`. |
| `VerifyResult` (`current`, `superseded`) | `DeviceRegistry/VerifyResult.swift` | Swift-only | Outcome of `SlotTable.verify`; `superseded` leads to `SyncError.reenrollRequired`. |
| `SlotLongInactivityWindow` (30 days), `SlotGhostWindow` (1 hour) | `DeviceRegistry/SlotLongInactivityWindow.swift`, `DeviceRegistry/SlotGhostWindow.swift` | Swift-only | Eviction windows for long-inactive and never-heartbeated slots. |
| `OutboxDrainDebouncer` (`arm(now:)`, `cancel()`, `Constants`) | `Loop/OutboxDrainDebouncer.swift` | Swift-only | Fires its trigger once write activity quiets: a 2 s coalescing window, a 10 s maximum latency from the first write of a burst. |
| `PollTier`, `PollTierPolicy` | `Loop/PollTier.swift`, `Loop/PollTierPolicy.swift` | Swift-only | See the CloudKit section of § 7. |

#### ConvergenceKit SecretSync contracts (`Sources/ConvergenceKit/SecretSync/`, Swift-only)

These are contracts only: they validate structure and fail closed, but
select no algorithm and perform no crypto. The AppleSecurity target
implements them. The folder holds one file per type or protocol (119 files);
the table groups them by contract area.

| Contract area | Public types and protocols |
|---|---|
| `SecretSyncCanonicalEncoding` | `SecretSyncContractError` (fail-closed contract errors); `SecretSyncCanonicalDomain` (domain labels that keep one record kind's bytes from being read as another); `SecretSyncCanonicalField`, `SecretSyncCanonicalDocument` (typed fields and a strictly parsed document); `SecretSyncCanonicalEncodable` (a model that supplies tagged values); `SecretSyncDigesting` (digest seam; no hash is selected here); `SecretSyncCanonicalEncoding` (the deterministic big-endian frame for every signed or digested input). |
| `SecretSyncEnvelopeContracts` | `SealedPayload` (immutable opaque ciphertext generation bound to scope, snapshot, policy and generation); `RecipientKeyEnvelope` (per-device wrapped access to one generation); `RecoveryEnvelopeUsage`, `RecoveryEnvelope` (recovery wrapping, distinct from routine recipients). |
| `SecretSyncIdentityContracts` | `TrustedDeviceID` (stable trust-plane device identity, unrelated to the HLC `DeviceSlot`); `DeviceCredentialID`; `SecretScopeID`; `SecretGenerationID`; `SecretRecordDigest` (fixed-width opaque digest); `SigningPublicKeyDescriptor`, `KeyAgreementPublicKeyDescriptor` (type-distinct public keys); `TrustedDeviceEnrollmentAuthority`, `GlobalRecoveryEnrollmentAuthority`, `DeviceCredentialEnrollmentProvenance`, `DeviceCredentialEnrollmentProof` (enrollment authority and evidence); `TrustedDeviceCredentialStatus`, `TrustedDeviceCredential`; `DeviceTrustState`, `DeviceTrustRecord` (content-addressed trust state). |
| `SecretSyncKeyCustodyProtocols` | `SecretSyncInterfaceError`; `SigningPrivateKeyHandle`, `KeyAgreementPrivateKeyHandle` (opaque, non-exportable handles); `SigningProofOfPossessionRequest`, `KeyAgreementProofOfPossessionRequest`, `SigningProofOfPossessionResult`, `KeyAgreementProofOfPossessionResult`; protocols `SecretSyncSigningPublicCredentialRetrieving`, `SecretSyncKeyAgreementPublicCredentialRetrieving`, `SecretSyncSigningKeyCustody`, `SecretSyncKeyAgreementKeyCustody`. |
| `SecretSyncPolicyContracts` | `SecretScopeSnapshot` (exact product-supplied scope membership); `RecoveryRecipientDescriptor` (the separately typed break-glass recipient); `SecretPolicyEpoch` (immutable policy for one monotonic epoch); `SecretSignatureVerifying` (verification seam); `SignedSecretPolicyEpoch`. |
| `SecretSyncPolicyStoreProtocols` | `SecretPolicyStoreHead`; `SecretRecoveryPublicationCapability` (validator-bound, no public initializer); `SecretRecoveryAdvanceCancellationResult`; `SecretPolicyAdvancePrecondition`; `SecretPolicyAdvanceResult`; `SecretPolicyStoreEntry`; protocol `SecretSyncPolicyStore` (append-only storage seam; transport, not authority). |
| `SecretSyncPurgeStoreProtocols` | `PurgeArtifactReceiptKey`; `PurgeArtifactCategoryReceipt`; `PurgeArtifactReceiptRecordingResult`; `PurgeAdmissionStatus`; `PurgeAdmissionSnapshot` (fail-closed by default); `NeverReconnectedPurgeFact`; protocol `SecretSyncPurgeStore`. |
| `SecretSyncRecoveryAuthorityContracts` | `FullLossRecoveryContractError`; `FullLossRecoveryContract` (frozen identifiers and bounds); `FullLossRecoveryChallenge`; `FullLossRecoveryWarningAcknowledgement`; `FullLossRecoveryCandidateSemantics`; `FullLossRecoveryPossessionRole`, `FullLossRecoveryPossessionChallenge`; `GlobalRecoveryTransitionIntent`; `FullLossRecoveryAuthorization`; protocol `FullLossRecoveryProofVerifying`. |
| `SecretSyncRecoveryProtocols` | `BlindRecoveryConfirmationEvidence`; `RecoveryEnrollmentRequest`; `RecoveryRotationRequest`; `BreakGlassRecoveryRequest`; `RecoveryOperationEvidence`; `RecoveryPreparedTransition`; protocol `SecretSyncRecoveryRecipientCustody`. |
| `SecretSyncTransitionContracts` | `PurgeArtifactCategory`; `PurgeRequirement`; `PurgeReceiptStatus`; `SignedPurgeReceipt` (alias `PurgeReceipt`); `SecretTransitionState`; `SecretTransitionCommit`; `SecretControlRecords`; `SecretControlSnapshot` (constructible only through the validator); `SecretBootstrapFreshnessCommitment`; protocol `ExternalBootstrapFreshnessAnchor` (a non-local freshness source); `SecretPolicyValidationError`; `SecretPolicyValidator` (pure admission validator). |
| `SecretSyncTrustStoreProtocols` | `ApprovedDeviceTrustSnapshot`; `GlobalTrustedGroupSnapshot`; `SecretSyncTrustSnapshot`; protocol `SecretSyncTrustStore`. |

#### ConvergenceKitCloudKit (Swift-only)

| Symbol | File | Purpose |
|---|---|---|
| `CloudKitDatabaseProtocol` (`modifyRecords`, `fetch`, `fetchZoneChanges`, `modifyRecordZones`, `modifySubscriptions`) | `Transport/CloudKitDatabaseProtocol.swift` | Seam over the `CKDatabase` operations the engine uses; `CKDatabase` conforms through an extension, tests script fakes. |
| `CloudKitZoneChanges` | `Transport/CloudKitZoneChanges.swift` | Constructible mirror of `CKDatabase.RecordZoneChanges`. |
| `RetryPolicy` (`baseDelay`, `maxDelay`, `jitterFraction`, `default` = 1 s / 60 s / 0.2, `delay(...)`) | `Engine/RetryPolicy.swift` | Pure exponential backoff with injectable jitter. |
| `PushOutcome` (`confirmedIDs`, `retryIDs`, `parkedIDs`, `reclaimNeeded`, `pushedCount`, `retryAfterFloorMs`) | `Engine/PushOutcome.swift` | Classified outcome of one `modifyRecords` call. `retryAfterFloorMs` (`Int64?`) is the largest usable per-record `retryAfterSeconds` hint among the batch's `retryableBackoff` failures, in milliseconds, capped at 300 s; nil when no usable hint. NaN, zero and negative hints are ignored. The engine keeps it as a pending floor that the next push cycle waits out before it starts, then clears. |
| `PushResults` (`process(...)`) | `Engine/PushResults.swift` | Classifies per-record save results into a `PushOutcome`. |
| `CKErrorClass` (`retryableBackoff`, `reclaim`, `conflict`, `permanent`), `ReclaimKind`, `PermanentReason` | `Engine/CKErrorClass.swift`, `Engine/ReclaimKind.swift`, `Engine/PermanentReason.swift` | The transport-response posture for a per-record CKError; any non-CKError classifies as `retryableBackoff`. |
| `SchedulerPullFn`, `SchedulerSleepFn`, `SchedulerGCFn`, `AdaptivePollScheduler` | `Engine/SchedulerPullFn.swift`, `Engine/SchedulerSleepFn.swift`, `Engine/SchedulerGCFn.swift`, `Engine/AdaptivePollScheduler.swift` | See the CloudKit section of § 7. |
| `SlotClaimOperation` (`claim(preferring:)`) | `Registry/SlotClaimOperation.swift` | Compare-and-swap claim of a device slot in CloudKit; database, RNG, clock and sleep are injected. |
| `EpochFence` (`heartbeat(...)`) | `Registry/EpochFence.swift` | Before each push, verifies this device's `(slot, epoch)` is current and heartbeats `last_active_hlc` with a conditional save. |
| `SlotRecordMapping` (`recordID(slot:zoneID:)`, `allRecordIDs(zoneID:)`, `record(from:zoneID:)`, `populate(record:from:)`, `slot(from:)`) | `Registry/SlotRecordMapping.swift` | Factory and decoder for the 15 slot records `slot_1`…`slot_15` in the manifest's zone. |
| `pushZoneBatch(records:deletions:batchFingerprint:manifest:database:)` → `ZonePushProof` | `pushZoneBatch.swift` | Pushes a prepared batch and returns a typed proof derived only from what the database returned. |
| `ZonePushProof`, `ZoneRecordPushOutcome` (`saved`, `deleted`, `failed`), `ZonePartialFailureSummary`, `ZonePushProofError` (`resultMismatch`, `decodeFailure`) | `ZonePushProof.swift`, `ZoneRecordPushOutcome.swift`, `ZonePartialFailureSummary.swift`, `ZonePushProofError.swift` | The proof, per-record outcomes, partial-failure summary and errors. The proof never claims batch success when a partial-failure summary is present. |
| `takeZoneSnapshot(zoneID:manifest:database:)` → `ZoneSnapshotResult` | `ZoneSnapshot.swift` | Complete, paginated, read-only snapshot of a zone from history start. |
| `ZoneRecordIdentity`, `ZoneSnapshotResult`, `ZoneSnapshotError` | `ZoneRecordIdentity.swift`, `ZoneSnapshotResult.swift`, `ZoneSnapshotError.swift` | Record identity (type plus name), the snapshot result, and its errors. |
| `SecretSyncCloudKitPolicyStore` (actor, `SecretSyncPolicyStore`), `SecretSyncCloudKitPolicyStoreError` | `SecretSync/SecretSyncCloudKitPolicyStore.swift`, `SecretSync/SecretSyncCloudKitPolicyStoreError.swift` | CloudKit-backed append-only policy store; staged records are non-authoritative until `compareAndAdvance`. |
| `SecretSyncHeadCAS` (actor), `SecretSyncHeadCASError` | `SecretSync/SecretSyncHeadCAS.swift`, `SecretSync/SecretSyncHeadCASError.swift` | Sole writer of the mutable scope-head record; every replacement starts from the fetched record and its change tag. |
| `SecretSyncProtectedHeadProviding`, `SecretSyncFreshnessAuthority`, `SecretSyncRecoveryTransportCandidate`, `SecretSyncFreshnessTransport` (actor), `SecretSyncFreshnessTransportError` | `SecretSync/SecretSyncProtectedHeadProviding.swift`, `SecretSync/SecretSyncFreshnessAuthority.swift`, `SecretSync/SecretSyncRecoveryTransportCandidate.swift`, `SecretSync/SecretSyncFreshnessTransport.swift`, `SecretSync/SecretSyncFreshnessTransportError.swift` | Transport for normal-path freshness evidence and recovery candidates; CloudKit heads, account membership, zones and tokens are never accepted as authority. |
| `SecretSyncCloudKitZoneRole`, `SecretSyncCloudKitZones` (`zoneID(for:)`, `subscriptions()`) | `SecretSync/SecretSyncCloudKitZoneRole.swift`, `SecretSync/SecretSyncCloudKitZones.swift` | Closed control and payload zones and the record-to-zone routing; subscriptions only accelerate discovery. |
| `SecretSyncCloudKitRecordType`, `SecretSyncCloudKitError`, `SecretSyncCloudKitImmutableRecord`, `SecretSyncCloudKitScopeHead` | `SecretSync/SecretSyncCloudKitRecordType.swift`, `SecretSync/SecretSyncCloudKitError.swift`, `SecretSync/SecretSyncCloudKitImmutableRecord.swift`, `SecretSync/SecretSyncCloudKitScopeHead.swift` | Frozen record vocabulary, payload-free errors, validated immutable records and the single mutable head. |
| `SecretSyncCloudKitTransportTokens` | `Engine/SecretSyncCloudKitTransportTokens.swift` | Closed SecretSync change-token vocabulary; tokens carry no authorization or freshness meaning. |

#### ConvergenceKitFederation (Swift-only unless noted)

| Symbol | File | Purpose |
|---|---|---|
| `FedOutboxEntry`, `FedOutboxStore` (`append`, `readBatch`, `confirm`, `count`, `deleteEntries(tableName:rowKeys:in:table:)`) | `FedOutboxEntry.swift`, `FedOutboxStore.swift` | The federation durable outbox (`_fed_outbox`); one JSON-encoded `SyncRecord` per entry, coalesced per `(table, rowKey)` by newest HLC. Its storage-based `append` reads the expunge fence in the same transaction and appends nothing for a fenced key (SPEC B-19). `@discardableResult deleteEntries(tableName: String, rowKeys: [UUID], in transaction: any StorageTransaction, table: String) async throws -> Int` deletes the queued entries of application table `tableName` for each of `rowKeys` from the outbox table `table`, inside the caller's transaction, and returns the count removed, under the shared drop rules (SPEC B-11). Rust keeps its outbox inside `federation.rs`; its drop is `fed_outbox_delete_entries`. |
| `FederationSyncEngine.outboxTable` (`"_fed_outbox"`), `FederationSyncEngine.pendingSkewTable` (`"_fed_pending_skew"`), `FederationSyncEngine.outboundFenceTable` (`"_fed_outbound_fence"`, added at side-schema version 8) | `FederationSyncEngine.swift` | Public static constants naming the Federation side tables, for the `table:` argument of `FedOutboxStore.deleteEntries`, the `sideTable:` argument of `PendingSkewQueue.deleteEntries` and the `sideTable:` argument of `OutboundFenceStore.fenceEntries`. The Rust functions target these tables without a parameter. |
| `HostedRelay` (`init(baseURL:bearerToken:transport:)`, `register(publicKey:)`) | `Relay/HostedRelay.swift` | HTTPS `Relay` for the federation SyncServer wire protocol. |
| `RelayHTTPRequest`, `RelayHTTPResponse`, `RelayHTTPTransport`, `URLSessionRelayHTTPTransport` | `Relay/RelayHTTPRequest.swift`, `Relay/RelayHTTPResponse.swift`, `Relay/RelayHTTPTransport.swift`, `Relay/URLSessionRelayHTTPTransport.swift` | Synchronous HTTP seam for `HostedRelay`; the transport throws only on connection, timeout or TLS failure, never on HTTP status. |
| `LANRelay` (`init(transport:)`, `closeChannel()`) | `Relay/LANRelay.swift` | `Relay` over an identity-pinned TLS channel on the local network. `send` throws on transport failure or an unknown peer key; `drain` never throws. |
| `LANRelayTransport` (`send(to:message:)`, `drain(for:)`, `close()` with a default no-op) | `Relay/LANRelayTransport.swift` | Injectable transport for `LANRelay`. The kit ships no production conformer; the test target supplies `FakeLANRelayTransport`. |
| `LANRelayTLSConfig` (`init(localIdentity:knownPeers:)`, `makeNWParameters()`) | `Relay/LANRelayTLSConfig.swift` | TLS parameters that present a self-signed P-256 identity and accept only known peer Ed25519 keys. |
| `LANRelayIdentityFactory` (`makeEphemeralIdentity(ed25519Fingerprint:)`), `LANRelayTLSError` | `Relay/LANRelayIdentityFactory.swift`, `Relay/LANRelayTLSError.swift` | Ephemeral self-signed P-256 `SecIdentity` carrying the Ed25519 fingerprint; never written to the persistent keychain. |
| `LANFederationServiceType` (`"_mootx01-fed._tcp"`), `lanFingerprintFromPublicKey(_:)` | `LAN/LANFederationServiceType.swift`, `LAN/lanFingerprintFromPublicKey.swift` | Bonjour service type; the 16-hex-character fingerprint (first 8 bytes of SHA-256 of the public key). |
| `LANFederationTXTRecord` | `LAN/LANFederationTXTRecord.swift` | The four-field TXT record: fingerprint, display name, protocol version, relay port. |
| `DiscoveredPeer` | `LAN/DiscoveredPeer.swift` | A peer seen over mDNS. Presence does not imply trust. |
| `DiscoveryVisibility` (`off`, `whileOpen`, `always`), `DiscoveryVisibilityPolicy` | `LAN/DiscoveryVisibility.swift`, `LAN/DiscoveryVisibilityPolicy.swift` | Discoverability setting persisted in `UserDefaults`; `off` when absent. |
| `LANDiscoverySession`, `NWLANDiscoverySession`, `FakeLANDiscoverySession` | `LAN/LANDiscoverySession.swift`, `LAN/NWLANDiscoverySession.swift`, `LAN/FakeLANDiscoverySession.swift` | Advertise/browse seam; the Network.framework conformer and an in-process fake. |
| `LANDiscovery` (`init(publicKey:displayName:relayPort:knownFingerprints:session:)`, `updateKnownFingerprints`, `startDiscovery`, `stopDiscovery`) | `LAN/LANDiscovery.swift` | LAN mDNS advertising and browsing for federation. |
| `proposalSigningBytes(_:)` | `proposalSigningBytes.swift` | Canonical pairing-proposal signing bytes; twin of Rust `proposal_signing_bytes`. |
| Rust `FederationSyncEngine::accept_pairing_proposal`, `load_or_mint_identity`, `TOMBSTONE_GC_RETENTION_SECS`, `TOMBSTONE_GC_INTERVAL_MS` | `rust/src/federation.rs` (pieces in `rust/src/federation/`) | Rust: see the Federation listing above. |
| Rust `fed_outbox_delete_entries(txn: &dyn StorageTransaction, table_name: &str, row_keys: &[Uuid]) -> StorageResult<usize>`, `fed_pending_skew_delete_entries(txn: &dyn StorageTransaction, table_name: &str, row_keys: &[Uuid]) -> StorageResult<usize>` | `rust/src/federation/fed_outbox_delete_entries.rs`, `rust/src/federation/fed_pending_skew_delete_entries.rs` (re-exported by `federation.rs` at the crate root) | Rust: drop the `_fed_outbox` and `_fed_pending_skew` entries of application table `table_name` for each of `row_keys`, inside the caller's transaction, and return the count removed, under the shared drop rules (SPEC B-10, B-11). The caller must have run the Federation engine's `enable` on the same storage instance (SPEC B-12). |
| Rust `fed_outbound_fence_entries(txn: &dyn StorageTransaction, table_name: &str, row_keys: &[Uuid]) -> StorageResult<usize>` | `rust/src/federation/outbound_fence.rs` (re-exported by `federation.rs` at the crate root) | Rust twin of `OutboundFenceStore.fenceEntries` for `_fed_outbound_fence`: fences application table `table_name` for each of `row_keys` inside the caller's transaction and returns the number of logical keys newly fenced. The rules are those of SPEC B-19: either stored spelling is the same key, the empty list does no I/O, at most 900 values per statement including the table name, every error propagates. The caller must have run the Federation engine's `enable` on the same storage instance (SPEC B-12). |
| Rust `SyncRecord::new_tombstone`, `SyncValueBox::array_nesting_depth` | `rust/src/record.rs` (pieces in `rust/src/record/`) | Rust: see the `SyncRecord` listing above. |

#### ConvergenceKitAppleSecurity (Swift-only)

The SecretSync v1 crypto and custody layer over CryptoKit, Security and
LocalAuthentication. It implements the core SecretSync contracts for one
closed algorithm suite and never negotiates or falls back.

| Group | Symbols | Purpose |
|---|---|---|
| Algorithm registry | `SecretSyncAlgorithmRegistry` (`resolve(...)`, suite constants), `SecretSyncAlgorithmSuite`, `SecretSyncAlgorithmSuiteIdentifiers`, `SecretSyncAlgorithmAvailability` | Closed registry for the single v1 suite (SHA-256, ECDSA P-256 raw64, HPKE P-256, AES-GCM-256). Identification only; the suite cannot be built from arbitrary identifiers. |
| Providers | `SecretSyncSHA256DigestProvider` (`SecretSyncDigesting`), `SecretSyncP256SignatureProvider` (`SecretSignatureVerifying`), `SecretSyncHPKEEnvelopeProvider`, `SecretSyncAESGCMProvider`, `SecretSyncV1CryptoProvider` (composition root), `SecretSyncGenerationKey` | Digest, low-S raw64 signatures, HPKE wrapping of 256-bit generation keys for routine and recovery recipients, and AES-GCM payload sealing. Each provider is built only from the registry-resolved suite. |
| Contexts and errors | `SecretSyncV1BoundContext`, `SecretSyncRecipientEnvelopeContext`, `SecretSyncRecoveryEnvelopeContext`, `SecretSyncV1CryptoError`, `SecretSyncAppleSecurityError` | Metadata authenticated by every ciphertext, typed envelope contexts, and payload-free failures. |
| Device custody | `SecretSyncSecureEnclaveCustody` (actor), `SecretSyncCustodyCredentialGeneration`, `SecretSyncCustodyError`, `SecretSyncForegroundAuthorizationSession` (actor) | Secure Enclave signing and agreement keys behind the core custody protocols; descriptors and handles are released only after fresh authorization; one explicit foreground session for hydration. |
| Proof of possession | `SecretSyncProofOfPossessionTranscript`, `SecretSyncSigningProofChallenge`, `SecretSyncAgreementProofChallenge`, `SecretSyncAgreementProofVerifier` | Versioned enrollment transcript and role-separated signing and agreement challenges with their verifiers. |
| Protected head | `SecretSyncProtectedHeadStore` (actor), `SecretSyncProtectedHeadAdvance` | Device-local rollback floor for validated head commitments in the Data Protection Keychain. Deliberately not an `ExternalBootstrapFreshnessAnchor`. |
| Recovery | `SecretSyncRecoveryKeyCustody` (actor, `SecretSyncRecoveryRecipientCustody`), `SecretSyncRecoveryConfirmationOperation`, `SecretSyncRecoveryConfirmationHandle`, `SecretSyncRecoveryCancellationResult`, `SecretSyncFullLossAuthorizationEvidence`, `SecretSyncRecoveryError` | Process-local recovery custody with a one-shot 24-word blind-confirmation gate; enrollment, ordinary rotation and break-glass staging; signs only the canonical full-loss intent. |

#### ConvergenceKitCloudKitTestSupport (Swift-only, integration tests only)

Public test-support product, imported with plain
`import ConvergenceKitCloudKitTestSupport` (S-262). Built from
`Tests/ConvergenceKitCloudKitTests/Harness/`: `TwoEstateFixture.swift`,
`ConvergenceReport.swift`, `FixtureError.swift`, `CloudZoneFake.swift`,
`FaultInjector.swift`, `FaultScript.swift` and `FaultTarget.swift`, one public
type each, and the extension files `CloudKitStateActor+TwoEstateFixture.swift`,
`TwoEstateFixture+WriteLocal.swift`, `TwoEstateFixture+Convergence.swift`,
`TwoEstateFixture+Inspection.swift`, `CloudZoneFake+ModifyRecords.swift` and
`CloudZoneFake+CloudKitDatabaseProtocol.swift`. Its three actors are Sendable;
its report and script/error values are Sendable and Equatable. The support target
keeps its own `@testable import ConvergenceKitCloudKit` and internal actor
extensions private to that module's implementation. No internal actor appears in
a public signature, and the shipping CloudKit engine gains no initializer or SPI.

**Fixture:** pass the caller's two already-open `Storage` values, including any
wrappers, and each estate's manifest. The fixture neither unwraps nor substitutes
them. Defaults describe the fixture's `TestKit` schema-1 `items` table, with an
`id` primary key, bidirectional HLC LWW, and zone `CVK-ICLOUD-P4`.

```swift
public actor TwoEstateFixture {
    public static let manifest: SyncManifest
    public static let zoneID: CKRecordZone.ID // default manifest's zone only
    public static func makeStorage() async throws -> any Storage
    public static func make() async throws -> TwoEstateFixture

    public let manifestA: SyncManifest
    public let manifestB: SyncManifest
    public let storageA: any Storage
    public let storageB: any Storage
    public let engineA: CloudKitSyncEngine
    public let engineB: CloudKitSyncEngine
    public let cloud: CloudZoneFake

    public init(storageA: any Storage, storageB: any Storage, cloud: CloudZoneFake,
                manifestA: SyncManifest = TwoEstateFixture.manifest,
                manifestB: SyncManifest = TwoEstateFixture.manifest)
    public func setUp() async throws
    public func detachAutomaticPush() async
    public func writeLocal(to engine: CloudKitSyncEngine, storage: any Storage,
                           table: String = "items", primaryKeyColumn: String = "id",
                           row: [String: TypedValue]) async throws
    public func writeA(table: String = "items", row: [String: TypedValue]) async throws
    public func writeB(table: String = "items", row: [String: TypedValue]) async throws
    @discardableResult
    public func runConvergence(rounds: Int = 2) async throws -> ConvergenceReport
    public func outboxCountA() async throws -> Int
    public func outboxCountB() async throws -> Int
    public func syncMetaA(table: String) async throws -> [StorageRow]
    public func syncMetaB(table: String) async throws -> [StorageRow]
    public func queryA(table: String = "items", id: UUID) async throws -> StorageRow?
    public func queryB(table: String = "items", id: UUID) async throws -> StorageRow?
    public func restartEngine(_ engine: CloudKitSyncEngine,
                              storage: any Storage) async throws -> CloudKitSyncEngine
    public func assertSyncMetaMatch(table: String) async throws
}
```

`setUp()` injects the shared fake before enabling each engine, with its own
manifest. It retains automatic outbox-drain pushes. For explicit transport or
scripted faults, call `detachAutomaticPush()` immediately after setup, before
writes or arming faults. It idempotently detaches that automatic drain for
`engineA` and `engineB`, so it does not consume faults in the background. It does
not cancel arbitrary concurrent pushes or act on replacement engines returned by
`restartEngine`. That helper disables its argument and returns a fresh engine
with its drain already detached; it does not replace either fixture property.
It uses `manifestA` for `engineA`, otherwise `manifestB`. The caller drives and
disables the returned engine directly.

`makeStorage()` opens only the default `items(id, title, value)` app schema;
engine setup ensures the sync side tables. `make()` creates both default
storages and a shared fake and calls setup. Writes with UUID keys wait for the
row's own new outbox entry, including coalesced rewrites; for other keys, any new
entry for that table can satisfy the wait. They check every 5 ms, sleeping
between checks, under a 30-second hang guard that only bounds a failure; the
wait returns as soon as the entry appears. `writeA`/`writeB` assume primary-key
column `id`; use `writeLocal` for another column. `queryA`/`queryB` also look up
`id`, trying UUID text before a typed UUID. Outbox counts measure the next batch
(up to 256 non-parked entries), not an unbounded queue. `assertSyncMetaMatch`
compares primary keys, packed HLCs and deletion flags and records Swift Testing
issues; it does not compare full-width HLC bytes or user values. Storage errors
propagate.

```swift
public struct ConvergenceReport: Sendable, Equatable {
    public let pushedA: Int
    public let pushedB: Int
    public let pulledA: Int
    public let pulledB: Int
    public var totalPushed: Int { get }
    public var totalPulled: Int { get }
}
public enum FixtureError: Error, Sendable, Equatable {
    case outboxTimeoutAfterWrite(table: String)
    case convergenceMismatch(detail: String)
}
```

A report sums receipts from the requested push-A, push-B, pull-A, pull-B rounds.
`pulledA`/`pulledB` and `totalPulled` count only those explicit pulls, not the
leading pulls inside `push()`. `outboxTimeoutAfterWrite` is the write-wait error;
`convergenceMismatch` carries a mismatch description, but the assertion helper
records issues instead of throwing that case. Reports are returned by the fixture,
not constructed through a public initializer.

**Cloud and scripts:**

```swift
public actor CloudZoneFake: CloudKitDatabaseProtocol {
    public init()
    public func setFaults(_ newFaults: FaultInjector?)
    public private(set) var callCount: Int
    public private(set) var dataModifyCallCount: Int
    public func seed(record: CKRecord)
    public func removeRecord(id: CKRecord.ID)
    public func setLegacyDeletions(_ ids: [CKRecord.ID])
    public func allDataRecords() -> [CKRecord]
    public func dataRecords(in zoneID: CKRecordZone.ID) -> [CKRecord]
    public func dataRecordCount(in zoneID: CKRecordZone.ID) -> Int
    // Public witnesses have the signatures of CloudKitDatabaseProtocol (§ 2).
}
public enum FaultScript: Sendable, Equatable {
    case networkError(detail: String)
    case rateLimitError
    case changeTokenExpired
    case serverRecordChanged
    case partialBatchFailure(count: Int)
    case partialBatchRateLimit(count: Int, retryAfter: Double)
}
public enum FaultTarget: Hashable, Sendable {
    case modifyRecords
    case fetch
    case fetchZoneChanges
    case modifyRecordZones
}
public actor FaultInjector {
    public init()
    public func enqueue(_ fault: FaultScript, for target: FaultTarget)
    public var isEmpty: Bool { get }
}
```

`CloudZoneFake` stores slot and data records, uses object-identity CAS and an
HLC-aware data merge, and returns the full current zone with a nil token on every
zone fetch. It is not a full CloudKit emulator: `atomically` does not provide
rollback, and zones are not tracked. Record removal alone emits no deletion;
`setLegacyDeletions` scripts the deletion IDs returned on later pulls. Record
inspection helpers exclude slot-registry records. Counters include faulted calls;
`dataModifyCallCount` excludes slot-only saves. Subscription saves/deletes are
idempotent and unscripted; subscription inspection and fake state stay internal.

Fault queues are FIFO per target, consumed once per eligible call. `.modifyRecords`
faults apply only to batches with application data, never slot-only claims or
heartbeats. Partial-batch scripts return failures for the first `count` data
records and merge the rest normally, without applying record-ID deletions; the
rate-limit variant carries `retryAfter` seconds on each failed record. For other
targets, partial scripts fall back to a whole-call network error. Other scripts
throw their named CloudKit error; `networkError.detail` is a script label, not
part of the generated error. `nextFault` and the error factory stay internal.

**Usage:** in an async throwing Swift Testing integration test, after the caller
has opened `storageA`/`storageB` on its app schemas and built `manifestA`/`manifestB`.
This example assumes a synced `notes` table with UUID primary key `id` and a text
`body` column; use the caller's names. Disable both engines in test teardown on
thrown exits as well as the successful path shown here.

```swift
import Foundation
import Testing
import PersistenceKit
import ConvergenceKit
import ConvergenceKitCloudKit
import ConvergenceKitCloudKitTestSupport

let cloud = CloudZoneFake()
let fixture = TwoEstateFixture(storageA: storageA, storageB: storageB, cloud: cloud,
                               manifestA: manifestA, manifestB: manifestB)
try await fixture.setUp()
await fixture.detachAutomaticPush()

let faults = FaultInjector()
await faults.enqueue(.partialBatchFailure(count: 1), for: .modifyRecords)
await cloud.setFaults(faults)
let id = UUID()
try await fixture.writeA(table: "notes", row: ["id": .uuid(id), "body": .text("hello")])
let failed = try await fixture.engineA.push() // per-record failure retains the entry
#expect(failed.pushed == 0)
#expect(await faults.isEmpty)
_ = try await fixture.engineA.push() // explicit retry delivers it
_ = try await fixture.engineB.pull()
#expect(try await fixture.queryB(table: "notes", id: id)?["body"] == .text("hello"))
let report = try await fixture.runConvergence(rounds: 1)
#expect(report.totalPushed == 0) // the explicit retry already drained the outbox
try await fixture.engineA.disable()
try await fixture.engineB.disable()
```

#### Federation observer-drain wait (test support, both ports)

Test support, not production API (SPEC § 7). Swift: the
`ConvergenceKitFederationTestSupport` product, imported with plain
`import ConvergenceKitFederationTestSupport`. Rust: the crate feature
`test-support` (off by default; enable it only from `[dev-dependencies]`),
module `convergence_kit::test_support`.

```swift
public struct FederationDrainMarker: Sendable {
    public let table: String
    public let primaryKeyColumn: String
    public let row: [String: TypedValue]
    public init(table: String, primaryKeyColumn: String = "id", row: [String: TypedValue])
}
public enum FederationObserverDrainError: Error, Sendable, Equatable {
    case missingMarker(table: String)
    case markerKeyNotUUID(table: String)
    case markerAlreadyQueued(table: String)
    case timedOut(table: String)
}
public enum FederationObserverDrain {
    public static func wait(storage: any Storage, manifest: SyncManifest,
                            markers: [FederationDrainMarker],
                            timeout: Duration = .seconds(30)) async throws
}
```

```rust
pub const DEFAULT_OBSERVER_DRAIN_TIMEOUT: Duration; // 30 s
pub struct FederationDrainMarker {
    pub table: String,
    pub primary_key_column: String,
    pub row: BTreeMap<String, TypedValue>,
}
impl FederationDrainMarker {
    pub fn new(table: impl Into<String>, primary_key_column: impl Into<String>,
               row: BTreeMap<String, TypedValue>) -> Self;
}
// Debug, Clone, PartialEq, Eq; Display and std::error::Error.
pub enum FederationObserverDrainError {
    MissingMarker { table: String },
    MarkerKeyNotUuid { table: String },
    MarkerAlreadyQueued { table: String },
    TimedOut { table: String },
    Storage { detail: String },
}
pub fn wait_for_observer_drain(storage: &Arc<dyn Storage>, manifest: &SyncManifest,
                               markers: &[FederationDrainMarker], timeout: Duration)
    -> Result<(), FederationObserverDrainError>;
```

- **Guarantee:** when the wait returns, every change made by a write call (a
  row-store write or a `transaction` call) that returned before the wait was
  called, on every push-eligible table of the manifest (direction not
  `pullOnly` / `PullOnly`), has been handled by that table's observer worker
  and its outbox append transaction has finished. No marker entry remains in
  `_fed_outbox`; the marker rows and their sync metadata stay in storage.
- **Not covered:** a write whose call had not returned when the wait began (in
  flight). It may land before or after the marker.
- **Caller duties:** a Federation engine enabled with `manifest` on this same
  storage instance; one marker per push-eligible table, keyed by a fresh UUID
  (`.uuid` / `TypedValue::Uuid`, or UUID text) used by nothing else during the
  wait; each marker a change its table's outbound path ships (not withheld by
  the authoriser, storm-killed by projection or fenced), or the wait times out.
- **Order of failures:** before any write, `missingMarker` / `MissingMarker`
  (the first push-eligible table without a marker, in manifest order), then
  `markerKeyNotUUID` / `MarkerKeyNotUuid`, then `markerAlreadyQueued` /
  `MarkerAlreadyQueued` (`_fed_outbox` already holds the key in either UUID
  spelling). After the writes, `timedOut` / `TimedOut` names the first marked
  table whose entry did not appear. A storage error is rethrown unchanged in
  Swift and returned as `Storage { detail }` in Rust.
- **Mechanics:** the wait upserts each marker row with local origin, polls
  `_fed_outbox` with a sleep of at most 10 ms between reads (never a spin; the
  timeout only bounds a failure), then deletes the marker entries in one
  transaction.
- **Refused alternatives (S-318):** no barrier in PersistenceKit (no production
  seam in another kit for a test); no exception that covers only PostgreSQL
  (both ports' tests must mean the same); no production API (test support
  only).

## § 3: Public functions

The free functions are:

- Swift: `envelopeSigningBytes(...)` and `proposalSigningBytes(_:)`
  (ConvergenceKitFederation), `lanFingerprintFromPublicKey(_:)`
  (ConvergenceKitFederation), `pushZoneBatch(...)` and `takeZoneSnapshot(...)`
  (ConvergenceKitCloudKit).
- Rust: `verify_signature`, `envelope_signing_bytes`, `load_or_mint_identity`,
  `fed_outbox_delete_entries`, `fed_pending_skew_delete_entries`,
  `fed_outbound_fence_entries` (`federation.rs`) and
  `proposal_signing_bytes` (`pairing.rs`).

The Swift drops by row key are methods: `OutboxStore.deleteEntries`,
`FedOutboxStore.deleteEntries` and `PendingSkewQueue.deleteEntries` (§ 2). The
Swift expunge fence write is a method too: `OutboundFenceStore.fenceEntries` (§ 2).

Everything else is a method on a type in § 2. Behavioral contracts for the
lifecycle methods are in SPEC § 4 (I-1…I-9) and § 5 (B-1…B-7).

## § 4: Errors

The `SyncError` enum. Conceptual meaning of each category: SPEC § 6.

**Swift:**

```swift
public enum SyncError: Error, Sendable, Equatable {
    case notEnabled
    case alreadyEnabled
    case schemaMismatch(expected: Int, received: Int)
    case kitMismatch(expected: String, received: String)
    case transportFailure(detail: String)
    case decodingFailure(detail: String)
    case encodingFailure(detail: String)
    case peerUnreachable(identity: String)
    case authenticationFailed(detail: String)
    case unsupportedTable(name: String)
    /// CloudKit-only. A CKRecord whose `recordName` could not be parsed as
    /// a UUID. Fabricating a UUID from a corrupt recordName would create a
    /// phantom local row that diverges on every subsequent sync round; the
    /// pull loop quarantines the record, counts it as a conflict, and
    /// continues to the next record rather than aborting the batch.
    case corruptRemoteIdentity(recordName: String)
    /// CloudKit-only. The device's `(slot, epoch)` pair has
    /// been superseded: the slot was evicted and its epoch bumped while this
    /// device was inactive.
    /// Raised by the push cycle's epoch-fence heartbeat, after the push cycle's leading pull and before any outbox entry is read.
    /// `enable()` detects supersession without raising this error by comparing the stored identity
    /// with its authoritative claim (a different slot, or the same slot at a higher epoch).
    /// It re-mints eligible surviving pending entries under that claim, excluding expunge-fenced keys
    /// (SPEC B-19), then persists the identity and updates the HLC generator before starting
    /// observers, the drain debouncer or data push/pull. Zone setup and registry I/O occur earlier.
    /// An unchanged slot and epoch re-mint nothing; the confirmed identity is still saved.
    /// A claim failure propagates its own error. A failed remint leaves the previous identity
    /// persisted, so a retry can detect supersession from its next claim.
    /// Push-time recovery claims a slot, re-mints and persists the identity, then continues the push.
    /// A claim may reuse the same slot. Re-minting neither recalls deliveries made before confirmation
    /// failure nor guarantees an HLC newer than every confirmed one; captured column HLCs are preserved.
    case reenrollRequired(slot: Int, staleEpoch: Int, currentEpoch: Int)
    /// CloudKit-only. All 15 assignable node-ID slots (1–15)
    /// are occupied by recently-active devices. No records are applied.
    /// Surfaced loud to the caller; the engine retries after a slot is freed.
    case slotExhausted(activeCount: Int)
    /// The HLC generator refused a stamp: its last stamp has no representable successor (R-295).
    case hlcCounterExhausted
    /// A side-schema ensure or attach met an older recorded schema or storage layout (SPEC § 6).
    case schemaUpgradeRequired(detail: String)
    /// A side-schema ensure or attach met a recorded version newer than this build (SPEC § 6).
    case schemaNewerThanBuild(detail: String)
}
```

**Rust:** (`SyncError` implements `std::error::Error` + `Display`;
`SyncResult<T> = Result<T, SyncError>`)

```rust
pub enum SyncError {
    NotEnabled,
    AlreadyEnabled,
    SchemaMismatch { expected: i32, received: i32 },
    KitMismatch { expected: String, received: String },
    TransportFailure { detail: String },
    DecodingFailure { detail: String },
    EncodingFailure { detail: String },
    PeerUnreachable { identity: String },
    AuthenticationFailed { detail: String },
    UnsupportedTable { name: String },
    /// The HLC generator refused a stamp: its last stamp has no representable successor (R-295).
    HlcCounterExhausted,
    // Slot-registry vocabulary, shared with Swift. Raised only by the CloudKit
    // backend, which has no Rust port; present so Rust code and tests can name it.
    ReenrollRequired { slot: i32, stale_epoch: i64, current_epoch: i64 },
    SlotExhausted { active_count: usize },
    /// Display: "schema upgrade required: <detail>" (SPEC § 6).
    SchemaUpgradeRequired { detail: String },
    /// Display: "schema newer than this build: <detail>" (SPEC § 6).
    SchemaNewerThanBuild { detail: String },
}
pub type SyncResult<T> = Result<T, SyncError>;
```

The two schema cases classify PersistenceKit's version refusals at every
side-schema ensure and attach, in both ports: `frozenSchemaRequiresMigration`
and `storageLayoutRequiresMigration` are `schemaUpgradeRequired`;
`schemaMismatch` is `schemaNewerThanBuild`; `detail` is `<step>: <storage
error text>` (SPEC § 6, ADR 0299). Status: built in ConvergenceKit's zone and
not yet on develop.

A storage error that SPEC § 6 does not classify reaches the caller of a
Federation engine entry in each port's idiom (R-308): Swift rethrows it
unchanged, and Rust returns `TransportFailure { detail }`, with a detail that
names the operation and the step and carries the error's text. Where SPEC
names an error case for a failure, that case governs both ports.

Both ports report a refused HLC stamp with the counter-exhausted error (Swift
`hlcCounterExhausted`, Rust `HlcCounterExhausted`, R-295). Swift
`OutboxStore.remintAll`, the CloudKit push heartbeat and the Federation push
throw it. The Rust Federation push returns it before any fence purge or send,
and the outbox entries stay retained. The observer sinks of both ports log the
refusal and withhold the change, and throw nothing. A Rust timestamp whose
seconds value is outside -2^53 to 2^53 is refused as
`DecodingFailure { detail }` by the fallible conversions
`TryFrom<SyncValueBox> for TypedValue` and `SyncValueMap::into_typed` (see the
timestamp units rule in § 2). The caller receives the error and decides the
recovery.

ConvergenceKit names its error enum `SyncError` (not `ConvergenceKitError`):
the type predates the `<Package>Error` naming convention and is the
stable wire-and-API name across both ports.

## § 5: Conformance test entry points

Run both ports through `make` from the repository root.

**Swift:**

```
make test-one DIR=packages/kits/ConvergenceKit
```

Test targets: `ConvergenceKitTests` (core types), `ConvergenceKitNoneTests`,
`ConvergenceKitCloudKitTests`, `ConvergenceKitFederationTests`,
`ConvergenceKitAppleSecurityTests`,
`ConvergenceKitSecretSyncConformanceTests` (`GROUP=integration` only) and
`ConvergenceKitConformanceTests` (the cross-port `ColumnHLCMap` and
Federation JSON conformance tests, run once). Shared fixtures live in the
`ConvergenceKitConformance` library target over InMemory PersistenceKit.

`ConvergenceKitCloudKitTests` needs no iCloud container: it runs against
`CloudZoneFake` (from `ConvergenceKitCloudKitTestSupport`) over InMemory and
SQLite PersistenceKit. Only its performance suites are gated, on
`MOOT_PERF_BENCH=1` (`make test-perf-bench`). The live-CloudKit and
physical-device proofs need signed hosts (`U3SignedHost`, `U7LiveProofHost`)
and run outside SwiftPM; their configuration and runner tests run in SwiftPM's integration group.

**Rust:**

```
make test-one DIR=packages/kits/ConvergenceKit/rust
```

Test modules (18), declared in `tests/main.rs`:
`tests/conflict_policy_vector_tests.rs`, `tests/federation_drop_tests.rs`,
`tests/federation_durable_outbox_tests.rs`,
`tests/federation_inbound_event_tests.rs`, `tests/federation_lww_tests.rs`,
`tests/federation_observer_drain_tests.rs`,
`tests/federation_observer_outbox_tests.rs`,
`tests/federation_outbox_overflow_probe_tests.rs`,
`tests/federation_projection_tests.rs`, `tests/federation_skew_tests.rs`,
`tests/federation_tests.rs`, `tests/field_lww_engine_tests.rs`,
`tests/integrity_hook_tests.rs`, `tests/json_conformance_tests.rs`,
`tests/none_engine_tests.rs`, `tests/outbound_decision_tests.rs`,
`tests/wire_format_tests.rs`, `tests/update_body_adoption_tests.rs`. A large
module keeps its tests in the folder of the same name (for example
`tests/federation_tests/`).

The shared timestamp-unit vectors, `packages/kits/ConvergenceKit/timestamp-unit-vectors.json`,
pin the instant, the truncation toward zero and the accepted and refused
boundaries of the timestamp units rule (§ 2) in both ports. Both port test
suites read the same file and execute its `wireToMillis`, `wireRefused` and
`millisToSeconds` sections. The `programmaticBoxAccepted`,
`programmaticBoxRefused`, `millisRoundTrip` and `millisRoundTripRefused` sections
are Rust-only: Swift uses `Date`, not a programmatic `Int64`-seconds box.

## § 6: Examples

```swift
import ConvergenceKit
import ConvergenceKitNone        // or …CloudKit / …Federation
import PersistenceKit

// Declare which tables sync, the zone, and conflict policy.
let manifest = SyncManifest(
    kitID: "Corpus",
    schemaVersion: 3,
    zoneIdentifier: "GeniusLocus-\(estateUUID)",
    tables: [
        SyncedTable(name: "chunks", primaryKeyColumn: "id",
                    conflictPolicy: .lastWriterWinsByHLC)
    ]
)

// Local-first default: no sync code paths active.
let engine: any SyncEngine = NoSyncEngine()
try await engine.enable(manifest: manifest, storage: storage)

// Drive one cycle and read the receipt.
let receipt = try await engine.push()        // pulled == 0
print(receipt.pushed, receipt.conflicts)

// Wake on remote activity.
Task {
    for await event in engine.subscribe() {
        if case .remoteChangesApplied(let n) = event { handle(n) }
    }
}

// Federation: two engines built on one relay. The relay is typed `any Relay`,
// so HostedRelay or LANRelay drops in here; FederationRelay is in-process.
// In-process pairing needs both engines on the same relay; one call pairs
// both sides.
let relay = FederationRelay()
let a = FederationSyncEngine(relay: relay)
let b = FederationSyncEngine(relay: relay)
try await a.enable(manifest: manifest, storage: storageA)
try await b.enable(manifest: manifest, storage: storageB)
try await a.pair(with: b, family: HyperplaneFamilySpec(seed: 0x5EED))
```

## § 7: Swift/Rust Concordance

One row per public contract concept. Each Swift symbol and Rust symbol
is a real top-level declaration in source. A Rust module file such as
`rust/src/types.rs` re-exports the symbols declared in the folder of the same
name (`rust/src/types/`). "Shape rule" states the sanctioned port difference.

### Core protocol + lifecycle

| Concept | Swift symbol | Rust symbol | Visibility | Shape rule | Status |
|---|---|---|---|---|---|
| Sync engine lifecycle contract | `SyncEngine` (`Sources/ConvergenceKit/SyncEngine.swift`) | `SyncEngine` (`rust/src/engine.rs`) | public protocol / pub trait | Swift async (`async throws`, `: Sendable`) / Rust sync (`&mut self`, `: Send`; `subscribe` → mpsc `Receiver` vs `AsyncStream`): sanctioned, cf. PersistenceKit no-async-runtime seam | Confirmed |

### Manifest / configuration value types

| Concept | Swift symbol | Rust symbol | Visibility | Shape rule | Status |
|---|---|---|---|---|---|
| Sync direction | `SyncDirection` (`Sources/ConvergenceKit/SyncDirection.swift`) | `SyncDirection` (`rust/src/types.rs`) | public enum / pub enum | Swift `String`-raw lowerCamel cases / Rust UpperCamel cases: identical variant set | Confirmed |
| Conflict policy | `ConflictPolicy` (`Sources/ConvergenceKit/ConflictPolicy.swift`) | `ConflictPolicy` (`rust/src/types.rs`) | public enum / pub enum | Swift `String`-raw / Rust plain enum; 5 variants including `fieldLevelLWW` / `FieldLevelLWW`; both default LWW-by-HLC; wire encodes as camelCase "fieldLevelLWW" (both legs) | Confirmed |
| Synced-table declaration | `SyncedTable` (`Sources/ConvergenceKit/SyncedTable.swift`) | `SyncedTable` (`rust/src/types.rs`) | public struct / pub struct | Swift memberwise `init` w/ defaults / Rust `new` + builder (`with_direction`, `with_conflict_policy`, `with_excluded_columns`); `excludedColumns: Set<String>` (Swift) / `excluded_columns: HashSet<String>` (Rust): serde default empty; `allowsTombstones` / `allows_tombstones` default false, Rust `with_tombstones()` | Confirmed |
| Sync manifest | `SyncManifest` (`Sources/ConvergenceKit/SyncManifest.swift`) | `SyncManifest` (`rust/src/types.rs`) | public struct / pub struct | common table/schema identity plus local integrity hook and outbound authorizer in both ports; Swift-only encrypted columns, HLC representation, table-scoped CK IDs and commit barrier; Rust hook fields are serde-skipped | Confirmed |
| CloudKit HLC wire representation | `HLCWireRepresentation` (`Sources/ConvergenceKit/HLCWireRepresentation.swift`) | n/a | public enum / n/a | Swift-only: a local CloudKit encoding directive (`legacyPacked` default, `fullWidthV2` = 16-byte `HLC.wireBytes`), never transmitted. The federation and JSON HLC wire form is full width in both ports. | Confirmed |
| Outbound authorizer | `OutboundSyncAuthorizing` (`Sources/ConvergenceKit/OutboundSyncAuthorizing.swift`) | `outbound_authorization::OutboundSyncAuthorizing` (`rust/src/outbound_authorization.rs`) | public protocol / pub trait | Swift `async throws -> Bool` / Rust `-> SyncResult<bool>`; Rust module is not re-exported at the crate root | Confirmed |
| Outbound decision | `OutboundDecision`, `SyncManifest.outboundDecision(for:)` (`Sources/ConvergenceKit/OutboundDecision.swift`, `Sources/ConvergenceKit/SyncManifest+OutboundDecision.swift`) | `outbound_authorization::OutboundDecision`, `SyncManifest::outbound_decision` (`rust/src/outbound_authorization.rs`) | public enum + method / pub enum + method | Same three outcomes; Swift `.withholdAfterError(any Error)` / Rust `WithholdAfterError(SyncError)`; Swift `async`, Rust sync; neither throws | Confirmed |
| Applied batch | `AppliedBatch` (`Sources/ConvergenceKit/AppliedBatch.swift`) | `AppliedBatch` (`rust/src/types.rs`) | public struct / pub struct | `storage`, `appliedByTable`/`applied_by_table`, `deletedByTable`/`deleted_by_table`; Swift hook `async throws`, Rust `IntegrityHookFn` returns `Result<(), SyncError>` | Confirmed |

### Cycle result + observation value types

| Concept | Swift symbol | Rust symbol | Visibility | Shape rule | Status |
|---|---|---|---|---|---|
| Cycle receipt | `SyncReceipt` (`Sources/ConvergenceKit/SyncReceipt.swift`) | `SyncReceipt` (`rust/src/types.rs`) | public struct / pub struct | Swift `timestamp: Date` / Rust `timestamp_secs: i64` (Unix epoch); counts `Int` vs `usize`; both expose `empty` | Confirmed |
| Event-stream payload | `SyncEvent` (`Sources/ConvergenceKit/SyncEvent.swift`) | `SyncEvent` (`rust/src/types.rs`) | public enum / pub enum | Swift labelled-associated cases / Rust struct-variant cases; 7 variants in both ports: 6 emitted by both (including `recordsHeldForMigration` / `RecordsHeldForMigration`) + `remoteWakeReceived` (Swift) / `RemoteWakeReceived` (Rust parity arm, never constructed on Rust side: CloudKit is Swift-only) | Confirmed |
| Coarse UI state | `SyncState` (`Sources/ConvergenceKit/SyncState.swift`) | `SyncState` (`rust/src/types.rs`) | public enum / pub enum | Swift `case error` / Rust `Errored`; Swift `Date?` / Rust `Option<i64>` secs; same 4 states | Confirmed |

### Wire format (`SyncRecord` and TypedValue boxing)

| Concept | Swift symbol | Rust symbol | Visibility | Shape rule | Status |
|---|---|---|---|---|---|
| Wire record | `SyncRecord` (`Sources/ConvergenceKit/SyncRecord.swift`) | `SyncRecord` (`rust/src/record.rs`) | public struct / pub struct | identical fields; `rowKey: UUID` vs `row_key: Uuid`; `syncDeleted: Bool?` vs `sync_deleted: Option<bool>` (B-9); `columnHLCs: ColumnHLCMap?` vs `column_hlcs: Option<ColumnHLCMap>` (B-8); both optionals omitted from JSON when nil; a present empty column map remains present and malformed maps fail decode; Codable JSON ↔ serde_json wire-compatible | Confirmed |
| Tombstone constructor | `SyncRecord(… event: .delete, values: nil, … syncDeleted: true)` (memberwise `init`) | `SyncRecord::new_tombstone` (`rust/src/record.rs`) | public init / pub fn | Swift builds a tombstone through the memberwise initializer; Rust has a named constructor. Same wire record | Confirmed |
| Column HLC map | `ColumnHLCMap` (`Sources/ConvergenceKit/FieldLWW/ColumnHLCMap.swift`) | `ColumnHLCMap` (`rust/src/record.rs`) | public struct / pub struct | Swift `[String: PackedHLC]` under `entries` key / Rust `BTreeMap<String, PackedHLC>` under `entries` key; both JSON-encode as `{"entries":{…}}`. Rust BTreeMap = alphabetical key order for deterministic encoding (C-8). | Confirmed |
| Field merge | `FieldLWWMerge.merge(incomingValues:incomingColumnHLCs:incomingRowHLC:localColumnHLCs:)` | Federation apply logic (`rust/src/federation/field_lww_merge.rs`) | public / private | Swift `incomingColumnHLCs: ColumnHLCMap?`; both ports distinguish an omitted map from a present empty map and apply SPEC B-8. | Confirmed |
| Payload row identity | `SyncRowIdentity.predicate(table:column:rowKey:primaryKey:)` | Federation row predicate (`rust/src/federation/payload_row_predicate.rs`) | public / private | Both match non-UUID TEXT payload keys as well as row-key UUID spellings. | Confirmed |
| Transactional column HLC read | `ColumnHLCStore.readAll(from:sideTable:tableName:primaryKey:)` (`from transaction: any StorageTransaction`) | Federation apply logic (`rust/src/federation/read_fed_column_hlcs.rs`) | public / private | Both read column stamps in the apply transaction for a held row. | Confirmed |
| Event kind | `SyncEventKind` (`Sources/ConvergenceKit/SyncEventKind.swift`) | `SyncEventKind` (`rust/src/record.rs`) | public enum / pub enum | Swift `init(from:)`/`asStorageEvent` / Rust `From`/`Into<StorageEvent>`; same insert/update/delete | Confirmed |
| Packed HLC | `PackedHLC` (`Sources/ConvergenceKit/PackedHLC.swift`) | `PackedHLC` (`rust/src/record.rs`) | public struct / pub struct | Swift `Int64`/`Int32` fields / Rust `i64`/`i32`; both bridge `HLC` | Confirmed |
| Fingerprint wire | `FingerprintWire` (`Sources/ConvergenceKit/FingerprintWire.swift`) | `FingerprintWire` (`rust/src/record.rs`) | public struct / pub struct | Swift 4×`UInt64` blocks / Rust 4×`u64`; both bridge `Fingerprint256` | Confirmed |
| Typed-value box | `SyncValueBox` (`Sources/ConvergenceKit/SyncValueBox.swift`) | `SyncValueBox` (`rust/src/record.rs`) | public struct / pub enum | Swift outer `struct{kind,payload}` wrapping nested `enum Payload` / Rust flat `enum` with `Serialize` through a derived serialization-only mirror (array-depth cap 3) and a hand-written `Deserialize` that reads `kind` and `payload` in either order over the raw payload text: same `{"kind","payload"}` JSON wire; Swift `.bytes` backs both `kind` `"blob"` and `"json"` ↔ Rust separate `Blob` and `Json(Vec<u8>)`; Swift `.timestamp` ↔ Rust `Timestamp`(i64 seconds, the box unit; see the timestamp-units row); Swift array nesting ↔ Rust `Array`; Rust `array_nesting_depth()` | Confirmed |
| Typed-value map | `SyncValueMap` (`Sources/ConvergenceKit/SyncValueMap.swift`) | `SyncValueMap` (`rust/src/record.rs`) | public struct / pub struct | Swift `[String:SyncValueBox]` / Rust `BTreeMap`; Swift `asTypedValues` / Rust `from_typed` (infallible) and `into_typed` (`SyncResult`, refuses timestamps outside -2^53..=2^53 seconds) | Confirmed |
| Timestamp units | Swift `Date` at the API; `SyncValueBox` payload is whole seconds (`Sources/ConvergenceKit/SyncValueBox.swift`) | `TypedValue::Timestamp(i64)` is epoch milliseconds; `SyncValueBox::Timestamp(i64)` is seconds (`rust/src/record.rs`) | public / pub | Deliberate difference. Rust outbound divides by 1000 truncating toward zero; Rust inbound is `TryFrom` and refuses seconds outside -2^53..=2^53 before multiplying by 1000. Encoded bytes are identical in both ports | Confirmed |

### Backends: None

| Concept | Swift symbol | Rust symbol | Visibility | Shape rule | Status |
|---|---|---|---|---|---|
| No-op engine (local-first default) | `NoSyncEngine` (`Sources/ConvergenceKitNone/NoSyncEngine.swift`) | `NoSyncEngine` (`rust/src/none.rs`) | public final class / pub struct | Swift `final class` / Rust `struct` (+`Default`); both conform to the engine contract, all cycles return `.empty` | Confirmed |

### Backends: Federation

| Concept | Swift symbol | Rust symbol | Visibility | Shape rule | Status |
|---|---|---|---|---|---|
| Federation engine | `FederationSyncEngine` (`Sources/ConvergenceKitFederation/FederationSyncEngine.swift`) | `FederationSyncEngine` (`rust/src/federation.rs`) | public final class / pub struct | Both ports auto-populate the outbox by subscribing the storage observer at `enable` (SPEC § 5, B-7); Rust also exposes an explicit `enqueue` for direct-record callers, which checks the expunge fence as the observer does (SPEC B-19); `init(relay: any Relay = FederationRelay())` vs `new(identity, relay)`. Both ports have a `pair` method and neither takes a relay argument (the relay is set at construction): Swift `pair(with:family:)` runs the signed handshake and registers the peer on both sides in one call (in-process, so both engines must be built on the same relay); Rust `pair(&mut self, peer, family)` runs the handshake and registers the peer on the caller's side only, so each side must call `pair` on the other. In both ports a side that holds its storage writes the peer to `_fed_peers` before it registers it, and a failed write fails the pairing with nothing registered and no peer-connected event (Swift throws the storage error, Rust returns `TransportFailure`: R-308, § 4). In both ports a Federation receipt counts unique outbox entries accepted by at least one peer, and reports 0 if none is accepted; it never multiplies records by peers. A fresh fence check precedes each peer handoff, followed by re-encoding and re-signing the survivors (SPEC B-19). An earlier acceptance still counts if a later check removes the entry. Any relay send failure retains all surviving entries for retry; fenced entries are purged independently. A normally completed push with at least one paired peer stamps the last push and emits exactly one push-completed event carrying its returned receipt, including for an empty batch or when no peer accepts. An empty batch sends no envelope and confirms no entries; a call with no paired peers returns an empty receipt without either completion effect. When every actual peer send succeeds, `push` confirms (deletes) its surviving outbox entries before it stamps the last push, builds the receipt or emits the push-completed event; a failed confirm fails the push with none of those (Swift throws the storage error, Rust returns `TransportFailure`: R-308, § 4). The confirm deletes entry by entry outside any transaction, so the entries deleted before the failing deletion are gone, and the failing entry and those after it stay in the outbox for the next push, where LWW at the receiver absorbs the re-delivery. | Confirmed |
| Pairing accepter leg | `FederationSyncEngine.acceptPairingProposal(_:proposerSignature:)` (`Sources/ConvergenceKitFederation/FederationSyncEngine.swift`) | `FederationSyncEngine::accept_pairing_proposal` (`rust/src/federation.rs`) | public method / pub fn | Both verify the proposer's signature over the proposal signing bytes and return a signed `PairingAcceptance`. Swift `async throws`, persists the proposer; Rust `&self` returning `SyncResult`, does not register the proposer | Confirmed |
| Federation identity bootstrap | (Swift: internal to `FederationStateActor`) | `load_or_mint_identity` (`rust/src/federation.rs`, free `pub fn`) | n/a / pub free fn | Rust exposes the load-or-mint of the `_fed_identity` key to the host; Swift does it inside the engine | Confirmed |
| Transport abstraction | `Relay` (`Sources/ConvergenceKitFederation/Relay.swift`) | `Relay` (`rust/src/federation.rs`) | public protocol / pub trait | Same hosted-relay seam, different verb shape: Swift inbox `send`/`drain` (poll) / Rust `register`(→`Receiver`)/`broadcast` + `send_to` (push, targeted). Rust has an additional `send_to(from:to_public_key:envelope:) -> Result<(), String>` that routes to one specific peer by public key: used by `push` to honor the pairing boundary; an `Err` keeps the record in the durable outbox. Both carry the signed envelope; bound `Sendable` vs `Send + Sync` | Confirmed |
| In-process relay | `FederationRelay` (`Sources/ConvergenceKitFederation/FederationRelay.swift`) | `FederationRelay` (`rust/src/federation.rs`) | public final class / pub struct | Swift `NSLock`-guarded inboxes / Rust `Mutex` + mpsc senders (+`Default`); same in-process semantics | Confirmed |
| HTTPS relay (hosted) | `HostedRelay` (`Sources/ConvergenceKitFederation/Relay/HostedRelay.swift`) | Rust twin deferred (client conformer Swift-first) | public final class / n/a | Conforms to `Relay`. Three-endpoint client: `register(publicKey:) throws` (POST /v1/register), `send(to:message:) throws` (POST /v1/send/{hex}), `drain(for:) → [SignedEnvelope]` (GET /v1/inbox/{hex}?after={cursor}). Injectable `RelayHTTPTransport` seam: `URLSessionRelayHTTPTransport` (production, DispatchSemaphore bridge) / `FakeRelayHTTPTransport` (tests, in-memory). Spec: `FEDERATION_SYNCSERVER_WIRE_PROTOCOL.md`. Cursor in-memory (non-persisted); LWW gate handles at-least-once re-delivery on restart. 409 dedup treated as success per §3.2. HTTP status → SyncError per §4. | Confirmed |
| HTTP transport seam | `RelayHTTPTransport` (`Sources/ConvergenceKitFederation/Relay/RelayHTTPTransport.swift`) | n/a | public protocol / n/a | Synchronous execute(request:) throws → response. Bridges the async URLSession API (production) to the sync Relay protocol contract. FakeRelayHTTPTransport (test target) is the in-memory implementation. | Confirmed |
| LAN relay | `LANRelay`, `LANRelayTransport`, `LANRelayTLSConfig`, `LANRelayIdentityFactory` (`Sources/ConvergenceKitFederation/Relay/`) | n/a | public final class + protocol + struct + enum / n/a | Swift-only for now. `Relay` conformer over an identity-pinned TLS channel; the transport is injected | Confirmed |
| LAN discovery | `LANDiscovery` and its session types (`Sources/ConvergenceKitFederation/LAN/`) | n/a | public final class / n/a | Swift-only. Bonjour `_mootx01-fed._tcp` advertising and browsing | Confirmed |
| Signed wire envelope | `SignedEnvelope` (`Sources/ConvergenceKitFederation/SignedEnvelope.swift`), `PayloadKind` (`PayloadKind.swift`), `envelopeSigningBytes(...)` (`envelopeSigningBytes.swift`) | `SignedEnvelope` (`rust/src/federation.rs`), `PayloadKind` (same file), `envelope_signing_bytes` (same file) | public struct+enum+func / pub struct+enum+fn | Unified batch envelope: both ports carry `sender_public_key` (32B Ed25519), `payload_kind` (`syncRecordBatch`=0x01; pairing kinds 0x10, 0x11), opaque `payload` (JSON `[SyncRecord]` batch), `signature` (Ed25519 over canonical bytes: NOT raw JSON), `hlc` (batch-level). Canonical signing bytes are deterministic and byte-identical cross-port; golden vector in both test suites. `payload_kind` is the extension point for a future field-write-event batch (0x02 reserved). Shape rule: Swift `Data`/`UInt8` vs Rust `Vec<u8>`/`u8`, same encoding | Confirmed |
| Peer identity | `PeerIdentity` (`Sources/ConvergenceKitFederation/PeerIdentity.swift`) | `PeerIdentity` (`rust/src/federation.rs`) | public struct / pub struct | Swift `publicKey: Data` (32B Ed25519) / Rust `public_key: [u8;32]` | Confirmed |
| Local identity (signing key) | `LocalIdentity` (`Sources/ConvergenceKitFederation/LocalIdentity.swift`) | `LocalIdentity` (`rust/src/federation.rs`) | public struct / pub struct | Swift `Curve25519.Signing.PrivateKey` from swift-crypto (`import Crypto`) / Rust ed25519-dalek key; Swift `init()`/`init(privateKeyBytes:)`/`sign` ↔ Rust `generate`/`from_secret`/`secret_bytes`/`public_key_bytes`/`sign`. Crypto backend differs by platform but both are Ed25519, byte-compatible keys/signatures | Confirmed |
| Signature verification | `FederationSignature` (`Sources/ConvergenceKitFederation/FederationSignature.swift`) | `verify_signature` (`rust/src/federation.rs`, free `pub fn`) | public enum (static `verify`) / pub free fn | Swift wraps verify in a caseless namespace enum / Rust exposes a free function: same Ed25519 verify behavior, no Rust namespace type by idiom | Confirmed |
| Outbox drop by row key | `FedOutboxStore.deleteEntries(tableName:rowKeys:in:table:)` (`Sources/ConvergenceKitFederation/FedOutboxStore+Confirm.swift`) | `fed_outbox_delete_entries` (`rust/src/federation.rs`, free `pub fn`, re-exported at the crate root) | public method / pub free fn | Same behaviour (SPEC B-11): deletes the entries of application table `tableName` for each UUID row key inside the caller's transaction and returns the count removed; a key matches in either port's stored spelling (Swift uppercase, Rust lowercase). Swift `async throws -> Int` (`@discardableResult`) and takes the outbox table as `table:` / Rust synchronous, `&dyn StorageTransaction`, `&[Uuid]`, `StorageResult<usize>`, fixed to `_fed_outbox`. Swift-only twin for CloudKit: `OutboxStore.deleteEntries(tableName:rowKeys:in:)` on `_ck_outbox` | Confirmed |
| Observer-drain wait (test support) | `FederationObserverDrain.wait(storage:manifest:markers:timeout:)`, `FederationDrainMarker`, `FederationObserverDrainError` (`Tests/ConvergenceKitFederationTestSupport/`: `FederationDrainMarker.swift`, `FederationObserverDrainError.swift`, `FederationObserverDrain.swift`, product `ConvergenceKitFederationTestSupport`) | `wait_for_observer_drain`, `FederationDrainMarker`, `FederationObserverDrainError`, `DEFAULT_OBSERVER_DRAIN_TIMEOUT` (`rust/src/federation/test_support.rs` and its `test_support/` child files, feature `test-support`, `convergence_kit::test_support`) | public (test-support product) / pub (feature-gated) | Same guarantee, inputs, refusal order and marker cleanup (§ 2, SPEC § 7). Deliberate differences: Swift rethrows a storage error unchanged, Rust returns `Storage { detail }`; Swift has a default `timeout` argument (30 s), Rust the constant `DEFAULT_OBSERVER_DRAIN_TIMEOUT` (30 s); Swift is `async throws`, Rust is synchronous and sleeps between reads. Neither is production API | Confirmed |
| Pending-skew drop by row key | `PendingSkewQueue.deleteEntries(tableName:rowKeys:in:sideTable:)` (`Sources/ConvergenceKit/SkewQueue/PendingSkewQueue+Purge.swift`) | `fed_pending_skew_delete_entries` (`rust/src/federation.rs`, free `pub fn`, re-exported at the crate root) | public method / pub free fn | Same behaviour (SPEC B-10, B-11); one key can drop several entries. Swift serves `_ck_pending_skew` and `_fed_pending_skew` through `sideTable:` / Rust is fixed to `_fed_pending_skew` (no CloudKit queue in Rust). Return and error shapes as the outbox drop | Confirmed |
| Federation side-table names | `FederationSyncEngine.outboxTable` (`"_fed_outbox"`), `FederationSyncEngine.pendingSkewTable` (`"_fed_pending_skew"`), `FederationSyncEngine.outboundFenceTable` (`"_fed_outbound_fence"`) (`Sources/ConvergenceKitFederation/FederationSyncEngine.swift`) | n/a | public static let / n/a | Swift passes the table name to the drop and fence calls; the Rust functions name their tables internally, so Rust has no public constant | Confirmed |
| Outbound expunge fence write | `OutboundFenceStore.fenceEntries(tableName:rowKeys:in:sideTable:)` (`Sources/ConvergenceKit/OutboundFenceStore.swift`); `CKSideSchema.outboundFenceTable` (`"_ck_outbound_fence"`) | `fed_outbound_fence_entries` (`rust/src/federation/outbound_fence.rs`, free `pub fn`, re-exported by `federation.rs` at the crate root) | public method / pub free fn | Same behaviour (SPEC B-19): fences the keys of one application table inside the caller's transaction and returns the number of logical keys newly fenced; either UUID spelling is the same key, canonical lowercase is stored, the empty list does no I/O, every error propagates. Swift `async throws -> Int` (`@discardableResult`) serves both fence tables through `sideTable:` (CloudKit at side schema v11, Federation at v8); Rust is fixed to `_fed_outbound_fence`, and it has no CloudKit fence. The CloudKit fence table is named by a Swift-only constant on `CKSideSchema` (§ 2) | Confirmed |

### Federation pairing handshake

| Concept | Swift symbol | Rust symbol | Visibility | Shape rule | Status |
|---|---|---|---|---|---|
| Hyperplane family spec | `HyperplaneFamilySpec` (`Sources/ConvergenceKitFederation/HyperplaneFamilySpec.swift`) | `HyperplaneFamilySpec` (`rust/src/pairing.rs`) | public struct / pub struct | Swift `seed: UInt64`, `dimension: Int=256` (default init) / Rust `seed: u64`, `dimension: u32`; `new(seed)`=256 + `with_dimension` | Confirmed |
| Pairing proposal | `PairingProposal` (`Sources/ConvergenceKitFederation/PairingProposal.swift`) | `PairingProposal` (`rust/src/pairing.rs`) | public struct / pub struct | Swift `Data` fields / Rust `Vec<u8>`; same `proposerPublicKey`/`proposedFamily`/`nonce` | Confirmed |
| Pairing acceptance | `PairingAcceptance` (`Sources/ConvergenceKitFederation/PairingAcceptance.swift`) | `PairingAcceptance` (`rust/src/pairing.rs`) | public struct / pub struct | Swift `Data` / Rust `Vec<u8>`; same accepter/acceptedFamily/signatureOfProposal | Confirmed |
| Proposal signing bytes | `proposalSigningBytes(_:)` (`Sources/ConvergenceKitFederation/proposalSigningBytes.swift`, free `public func`) | `proposal_signing_bytes` (`rust/src/pairing.rs`, free `pub fn`) | public free func / pub free fn | Canonical signing bytes (proposer public key, family seed, dimension, nonce; integers little-endian); Swift `Data` / Rust `Vec<u8>` | Confirmed |

### Error model

| Concept | Swift symbol | Rust symbol | Visibility | Shape rule | Status |
|---|---|---|---|---|---|
| Sync error enum | `SyncError` (`Sources/ConvergenceKit/SyncError.swift`) | `SyncError` (`rust/src/types.rs`) | public enum / pub enum | Swift `Error, Equatable` w/ labelled associated values / Rust struct-variant enum + `std::error::Error`+`Display`; 15 shared cases: the 10 categories, the slot-registry cases `reenrollRequired(slot:staleEpoch:currentEpoch:)` / `ReenrollRequired { slot, stale_epoch, current_epoch }` and `slotExhausted(activeCount:)` / `SlotExhausted { active_count }` (raised only by the CloudKit backend; present in Rust for vocabulary parity), `hlcCounterExhausted` / `HlcCounterExhausted` (R-295), and the schema cases `schemaUpgradeRequired(detail:)` / `SchemaUpgradeRequired { detail }` and `schemaNewerThanBuild(detail:)` / `SchemaNewerThanBuild { detail }` (ADR 0299; on ConvergenceKit's zone, not yet on develop, which has 13). Swift-only: `corruptRemoteIdentity(recordName:)`. Named `SyncError` (not `ConvergenceKitError`) by stable wire convention | Confirmed |
| Result alias | (Swift: `throws`, no result type) | `SyncResult<T>` (`rust/src/types.rs`) | n/a / pub type alias | Swift uses `throws`; Rust port has no async runtime so it returns `Result<T, SyncError>` aliased as `SyncResult`: sanctioned async/throws ↔ Result seam | Confirmed |

### CloudKit backend: Apple-platform-bound (Exempt)

CloudKit is an Apple framework with no Rust counterpart by design
(ConvergenceKit exposes CloudKit/Federation/None behind one protocol;
only Federation/None have Rust ports).

| Concept | Swift symbol | Rust symbol | Visibility | Shape rule | Status |
|---|---|---|---|---|---|
| Public CloudKit integration-test harness | `TwoEstateFixture`, `CloudZoneFake`, `FaultInjector`, `FaultScript`, `FaultTarget`, `ConvergenceReport`, `FixtureError` (`ConvergenceKitCloudKitTestSupport`, § 2) | n/a | public actors and value types / n/a | Swift-only under S-262 and Playground Rule 9, like the CloudKit backend it exercises. Plain consumer imports; internal engine seams stay inside the support target. | Exempt |

**`CloudKitSyncEngine` init signatures:**

```swift
public init(containerIdentifier: String? = nil, enablePolling: Bool = false)
public init(containerIdentifier: String? = nil, enablePolling: Bool = false,
            secretSyncDigester: any SecretSyncDigesting)
```

`enablePolling: Bool = false`: when `true`, `enable()` auto-starts an
`AdaptivePollScheduler`. Default `false` preserves existing test behavior
(manual push/pull drive).

**`CloudKitSyncEngine.nudge()`: external accelerator seam (B-11):**

```swift
public func nudge() async
```

Fire an immediate inbound pull and reset the poll tier to `fast`. This is
THE SEAM for external accelerators (SPEC B-11):

- **Remote-wake accelerator**: `OutboxDrainDebouncer` calls `nudge()` after each push cycle
  so the remote peer's response arrives sooner than idle cadence.
- **Remote notifications**: `handleRemoteNotification(userInfo:)` emits
  `remoteWakeReceived` and calls `nudge()` rather than `pull()` directly for
  a CloudKit zone-change notification on this engine's zone; the scheduler
  manages tier accounting.
- **Future**: Local IPC from a companion process calls `nudge()` to wake
  the poll loop.

Behavior: if a scheduler is active (`enablePolling: true`), delegates to
`AdaptivePollScheduler.nudge()` (interrupt sleep + reset tier). If no
scheduler is running, fires a one-shot `pull()` directly: safe to call
even without background polling.

**`AdaptivePollScheduler`: the poll loop actor:**

```swift
public typealias SchedulerPullFn = @Sendable () async throws -> SyncReceipt
public typealias SchedulerSleepFn = @Sendable (Duration) async throws -> Void
/// Called with the current wall-clock ms after each successful pull; runs
/// `TombstoneGC.compact` when the GC interval has elapsed. Errors are swallowed.
public typealias SchedulerGCFn = @Sendable (Int64) async throws -> Void

public actor AdaptivePollScheduler {
    public init(pull: @escaping SchedulerPullFn,
                sleep: @escaping SchedulerSleepFn = { d in try await Task.sleep(for: d) },
                // Backoff floor capped at the idle-tier interval (300 s); NaN retry-after ignored.
                retryPolicy: RetryPolicy = .default,      // backoff for consecutive retryable failures
                jitterSource: @escaping @Sendable () -> Double = { Double.random(in: 0..<1) },
                nowMs: @escaping @Sendable () -> Int64 = { /* wall-clock ms */ },
                gcFn: SchedulerGCFn? = nil)
    public func start()              // idempotent; loop ends when the last owner releases the scheduler
    public func stop()               // cancels loop + sleep and returns; a pull already in flight is not awaited; CloudKitSyncEngine.disable() awaits it (SPEC I-2)
    public func nudge()              // interrupt sleep + reset tier to fast
    public var currentTier: PollTier { get }
    public var nextIntervalMs: Int64 { get }
}
```

Injection seam: pass `sleep: { _ in }` in tests for immediate-return loops,
and fixed `jitterSource` and `nowMs` closures for determinism.
Sleep interruption: `nudge()` cancels an internal sleep sub-task WITHOUT
cancelling the main loop task. The loop does not retain the scheduler while
awaiting that sleep. When its last owner releases a scheduler after `start()`,
the loop ends and its pending sleep is cancelled without awaiting it.
`stop()` is unchanged: it cancels both tasks and remains the deterministic
boundary after which no further pull is scheduled.

**`PollTierPolicy`: pure tier decision table:**

```swift
public enum PollTier: Equatable, Sendable, CustomStringConvertible {
    case fast   // 20 s — recent remote or local activity
    case mid    // 90 s — activity receding
    case idle   // 5 min — zone quiescent
}

public struct PollTierPolicy: Sendable {
    public static let fastIntervalMs:     Int64 = 20_000   // 20 s
    public static let midIntervalMs:      Int64 = 90_000   // 90 s
    public static let idleIntervalMs:     Int64 = 300_000  // 5 min
    public static let activityWindowMs:   Int64 = 120_000  // 2 min hold-fast window

    public init()
    public var tier: PollTier { get }
    public var lastActivityMs: Int64? { get }
    public var nextIntervalMs: Int64 { get }

    public mutating func recordNonEmptyPull(nowMs: Int64)  // → fast, stamp activity
    public mutating func recordEmptyPull(nowMs: Int64)     // → hold fast (in window) or decay
    public mutating func recordNudge(nowMs: Int64)         // → fast, stamp activity
}
```

All mutation methods take `nowMs: Int64` (milliseconds since Unix epoch)
so the full transition table is deterministically testable without OS time
calls. `AdaptivePollScheduler` owns the clock and feeds `nowMs` here.

| Concept | Swift symbol | Rust symbol | Visibility | Shape rule | Status |
|---|---|---|---|---|---|
| CloudKit engine | `CloudKitSyncEngine` (`Sources/ConvergenceKitCloudKit/CloudKitSyncEngine.swift`) | n/a | public final class /:| Rust: none, Apple platform binding (CloudKit). `init(containerIdentifier:enablePolling:)` and `init(containerIdentifier:enablePolling:secretSyncDigester:)`. `subscribeAttached()`. The SecretSync control-store methods (§ 2). `nudge()` (B-11 seam). `registerZoneSubscription()`, `deregisterZoneSubscription()`, `handleRemoteNotification(userInfo:)` shipped (zone subscription + remote-wake accelerator). | Exempt |
| Adaptive poll scheduler | `AdaptivePollScheduler` (`Sources/ConvergenceKitCloudKit/Engine/AdaptivePollScheduler.swift`) | n/a | public actor /:| Rust: none, Apple platform binding. `SchedulerPullFn`, `SchedulerSleepFn`, `SchedulerGCFn` typealiases. Injected sleep, retry policy, jitter, clock and GC closure for testability. Shipped | Exempt |
| Poll tier policy | `PollTierPolicy`, `PollTier` (`Sources/ConvergenceKit/Loop/PollTierPolicy.swift`, `Sources/ConvergenceKit/Loop/PollTier.swift`) | n/a | public struct, public enum /:| Rust: none, CloudKit-specific. Pure table, no OS calls, `nowMs: Int64` injection. Shipped | Exempt |
| CKRecord ↔ row mapping | `CKRecordMapping` (`Sources/ConvergenceKitCloudKit/CKRecordMapping.swift`) | n/a | public enum /:| Rust: none, Apple platform binding (CloudKit). Plain and table-scoped record IDs, typed tombstone records, per-representation HLC encode and decode, and the SecretSync record mapping | Exempt |
| Inbound refusal log | `InboundRefusalLog` (`Sources/ConvergenceKit/InboundRefusalLog.swift`, package access: the ConvergenceKit engines and tests only): `static func tableLabel(_:declared:) -> String`, `static func line(table:key:reason:) -> String`, `static func write(table:key:reason:to: Logger)`, `@TaskLocal static var tap: (@Sendable (String) -> Void)?` | `federation::log_refused_record` (private) | package enum /:| One line per refused inbound record: table, key, fixed reason, no values (SPEC B-18). Swift logs through the engine's `Logger` (error, public) and the task's `tap` (nil in the product, bound by tests); Rust prints `[federation] refused inbound record: ...` to stderr (no logging dependency). | Shipped 1.13.0 |
| Decoded CKRecord | `DecodedRecord` (`Sources/ConvergenceKitCloudKit/DecodedRecord.swift`): stored: `table`, `rowKey`, `values`, `syncMeta: SyncMeta`, `isTombstone`, `columnHLCs`; computed: `hlc`, `schemaVersion`, `kitID`; public `init` | n/a | public struct /:| Rust: none, Apple platform binding (CloudKit). `hlc`/`schemaVersion`/`kitID` are computed accessors backed by `syncMeta`, not stored fields. | Exempt |
| CloudKit sync metadata | `SyncMeta` (`Sources/ConvergenceKitCloudKit/SyncMeta.swift`): fields: `hlc: HLC`, `schemaVersion: Int`, `kitID: String` | n/a | public struct /:| Rust: none, Apple platform binding (CloudKit). Introduced to separate sync metadata from app-data values in `DecodedRecord`. | Exempt |

---

*End of ConvergenceKit Interface.*
