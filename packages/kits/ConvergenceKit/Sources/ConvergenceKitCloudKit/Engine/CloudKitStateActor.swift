// CloudKitStateActor.swift
//
// Actor shell for CloudKitSyncEngine. Owns all mutable sync state:
// container, database seam, manifest, storage, observer tasks, subscriber
// continuations, HLC generator, server change token, device identity, and
// the enable/disable lifecycle.
// The outbound queue is NOT in-memory state: it is the durable _ck_outbox
// side table, written by recordOutbound and drained by PushCycle.
// Over 150 lines: an extension cannot hold stored properties, so every stored
// property stays in this declaration with its doc comment.
//
// The actor's methods live in extension files under Engine/:
//   CloudKitStateActor+Enable.swift           — enable(manifest:storage:)
//   CloudKitStateActor+Disable.swift          — disable()
//   CloudKitStateActor+RecordOutbound.swift   — outbound capture into _ck_outbox
//   CloudKitStateActor+Reenroll.swift         — re-enrollment after supersession
//   CloudKitStateActor+SecretSync.swift       — SecretSync control actor accessors
//   CloudKitStateActor+Subscribers.swift      — SyncEvent subscribers
//   CloudKitStateActor+CurrentState.swift     — currentState
//   CloudKitStateActor+IsStorageRefusal.swift — skew replay's refusal test
//   CloudKitStateActor+PurgeSupersededOutboxEntries.swift — outbox purge inside an inbound apply
//   CloudKitStateActor+ApplyLWWInboundDelete.swift        — LWW tombstone arm of applyInbound
//   CloudKitStateActor+ReadSyncHLC.swift / +WriteSyncHLC.swift — live-row stamp in _ck_sync_meta
//   CloudKitStateActor+ReadTombstoneHLC.swift / +WriteTombstoneHLC.swift — delete stamp
//   CloudKitStateActor+SyncMetaRow.swift      — one-row _ck_sync_meta read
//   SyncRecord+AsDecodedRecord.swift          — SyncRecord → DecodedRecord for skew replay
//
// Push, pull, conflict-policy application, sync-meta side table,
// and clock helpers live in sibling files under Engine/:
//   PushCycle.swift       — outbound push path (calls EpochFence before drain)
//   PullCycle.swift       — inbound pull + deletion path
//   ApplyInbound.swift    — conflict-policy apply switch
//   SyncMetaStore.swift   — _ck_sync_meta side table
//   EngineClock.swift     — nowMillis() helper
//
// Registry files under Registry/:
//   SlotRecordMapping.swift  — 15 well-known CKRecord ↔ DeviceSlot mapping
//   SlotClaimOperation.swift — CloudKit CAS claim flow
//   EpochFence.swift         — push-path epoch fence (heartbeat: EpochFence+Heartbeat.swift)

import Foundation
import CloudKit
import ConvergenceKit
import PersistenceKit
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// The substrate publishes conformance-gated, byte-identical
// Swift+Rust implementations of every primitive listed in
// docs/engineering/HARNESS_REFERENCE.md. If you
// need SimHash, Hamming, OR-reduce, Fingerprint256 ops, HammingNN
// top-K, HLC, AuditGate, MatrixDecay, AuditLogFold, Bradley-Terry,
// NMF, FFT, eigenvalue centrality, or any other substrate primitive,
// it's already in SubstrateTypes / SubstrateKernel / SubstrateML.
// CI catches drift four ways. See packages/libs/Substrate{Types,
// Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateTypes

// MARK: - State actor

actor CloudKitStateActor {
    let containerIdentifier: String?
    let secretSyncDigester: (any SecretSyncDigesting)?
    private var _container: CKContainer?
    var container: CKContainer {
        if let c = _container { return c }
        let c: CKContainer
        if let id = containerIdentifier {
            c = CKContainer(identifier: id)
        } else {
            c = CKContainer.default()
        }
        _container = c
        return c
    }

    /// Injectable CloudKit database seam.
    ///
    /// Set to `container.privateCloudDatabase` (through CKDatabase's
    /// CloudKitDatabaseProtocol conformance) during `enable()`. Tests can inject
    /// a fake by supplying `_testDatabase` before calling enable, or by testing
    /// SlotClaimOperation and EpochFence directly through their own injectable parameters.
    var database: (any CloudKitDatabaseProtocol)?

    /// Test-injection point for the CloudKit database seam.
    ///
    /// When non-nil, `enable()` uses this value instead of resolving
    /// `container.privateCloudDatabase`. Must be set BEFORE calling `enable()`.
    /// Only for use in ConvergenceKitCloudKitTests/Harness/.
    /// Production code must never set this — it remains nil in all non-test paths.
    var _testDatabase: (any CloudKitDatabaseProtocol)? = nil

    /// Observes the cursor-commit boundary in tests because CloudKit tokens are opaque.
    /// Runs before assignment and persistence; it does not report their success.
    var _willCommitPullCursor: (@Sendable () async -> Void)? = nil

    func setWillCommitPullCursorObserver(_ observer: (@Sendable () async -> Void)?) {
        _willCommitPullCursor = observer
    }

    /// Duration-based wait for a pending push retry-after floor; injectable in tests.
    var _pushSleep: SchedulerSleepFn = { try await Task.sleep(for: $0) }

    /// Sleep the drain debouncer built by `enable()` waits on before its trigger
    /// pushes; injectable in tests. Set it before `enable()`: each enable hands the
    /// current value to the debouncer it builds.
    var _drainSleep: SchedulerSleepFn = { try await Task.sleep(for: $0) }

    /// Per-record retry-after floor consumed before the next push's CloudKit calls.
    var pendingPushFloorMs: Int64?

    /// Advances on a new floor or disable so a resumed waiter cannot clear a newer floor.
    var pendingPushFloorGeneration: UInt64 = 0

    /// Advances on disable so a floor waiter cannot resume in a later enabled session.
    /// Separate from the floor generation: a new floor does not end the current session.
    var pushSessionGeneration: UInt64 = 0

    var manifest: SyncManifest?
    var storage: (any Storage)?
    var isEnabled: Bool = false
    var lastPushAt: Date?
    var lastPullAt: Date?
    var serverChangeToken: CKServerChangeToken?
    var observerTasks: [Task<Void, Never>] = []
    var subscribers: [AsyncStream<SyncEvent>.Continuation] = []

    /// Cancels observation without awaiting when released without `disable()`.
    deinit {
        for task in observerTasks { task.cancel() }
    }

    /// Persistent sync identity for this device.
    ///
    /// Loaded from `_ck_device_identity` during `enable()` and updated
    /// whenever the engine re-enrolls (slot or epoch superseded). PushCycle reads this
    /// to supply `identity:` to `EpochFence.heartbeat`.
    var currentIdentity: DeviceIdentity?

    /// Side table manager for persisting the device's (deviceUUID, slot, epoch).
    /// Stored so reenroll() can persist a new identity without storage being
    /// passed through the call chain.
    var identityStore: DeviceIdentityStore?

    /// Coalescing debouncer that fires push() after outbox write activity quiets.
    ///
    /// Created by enable() and cancelled by disable(). Nil when the engine is
    /// disabled. Prevents per-keystroke push storms (B-11): arm() is called after
    /// each successful OutboxStore.append, and the trigger fires push() once the
    /// coalescingWindow (2 s) elapses without a new write. The maxLatency ceiling
    /// (10 s) guarantees a trigger even under a sustained write stream.
    var drainDebouncer: OutboxDrainDebouncer?

    /// Optional SecretSync control actors. They are configured only by the
    /// additive engine initializer and share the already-injected database seam.
    var _secretSyncPolicyStore: SecretSyncCloudKitPolicyStore?
    var _secretSyncFreshnessTransport: SecretSyncFreshnessTransport?

    /// Monotonic HLC source for locally-originated changes that reach the push
    /// path without an HLC of their own.
    ///
    /// Initialized to a provisional value here; `enable()` immediately replaces
    /// it with a stable nodeID from the slot registry CAS claim. The provisional
    /// value is never used in production: `isEnabled` stays false until enable()
    /// completes, and `push()` guards on `isEnabled`.
    ///
    /// The nodeID comes from the slot registry's CloudKit CAS claim, which keeps
    /// the nodeIDs of concurrently active devices unique.
    var hlcGenerator = HLCGenerator(nodeID: Int32.random(in: 1...0x0F))

    init(
        containerIdentifier: String?,
        secretSyncDigester: (any SecretSyncDigesting)? = nil
    ) {
        self.containerIdentifier = containerIdentifier
        self.secretSyncDigester = secretSyncDigester
    }
}
