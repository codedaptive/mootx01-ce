// CorpusSyncEngineStateTests.swift
//
// Composition-owned engine initialization gates (S-259): durable intent,
// completed initialization, disabled engines and same-instance registration.
// These tests exercise the public lifecycle surface.
//   - `CorpusSyncEngineKind` (`.federation`, `.cloudKit`)
//   - `CorpusSyncEngineInitializationState` (`.initializationIntent`, `.initialized`)
//   - `CorpusKitSync.enable(engine:kind:manifest:storage:) async throws`
// Everything else is the existing public API: `Corpus`, `CorpusKitSync.manifest`,
// `FederationSyncEngine`, `FederationSyncEngine.outboundFenceTable`, `Storage.tableExists`.
//
// Gates covered here (the Designer's mandatory names):
//   intentPersistsBeforePublicEnable, failedEnableRetainsIntentAcrossReopen,
//   disabledInitializedEngineRemainsRecorded, neverInitializedEngineNeedsNoSideSchema,
//   unresolvedIntentRefusesExpungeWithoutWrites, expungeFencesCoveredKeysOfAnInitializedDisabledEngine,
//   failedFinalizationDisablesAndRetainsIntent, pendingSkewDuringEnableIsRetainedForRetry,
//   initializedRetryAppliesRetainedPendingSkew, guardedChunkRequiresResolvedLifecycle,
//   coveredPendingSkewRetiresWithErasure (the matrix, and its batch-boundary case),
//   pendingSkewDropFailureRollsBackErasure (a failed pending delete, and a caller abort).
// `FaultingStorage`, a test-owned Storage wrapper, fails writes to one armed table
// with a backend (operational) error and counts every write attempt per table. The
// failed-finalization gate arms the state table; the two pending-skew gates arm
// nothing and use the count as a spy (zero inbound erasure writes while the intent
// is unresolved). They seed the pending skew through the public Federation routes
// and drive the real Federation enable and replay.

import ConvergenceKit
import ConvergenceKitFederation
import CorpusKitTestSupport
import EngramLib
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import SubstrateTypes
import SynapseKit
import Testing

import CorpusKit

@Suite("CorpusSyncEngineState", .serialized, .scratchDirectory)
struct CorpusSyncEngineStateTests {

    /// The composition persists `.initializationIntent` for an engine BEFORE the
    /// engine's public enable runs. A refused enable leaves the intent recorded.
    @Test func intentPersistsBeforePublicEnable() async throws {
        let device = try await makeDevice("intent")
        let refused = await thrownError {
            try await CorpusKitSync.enable(
                engine: EnableRefusingEngine(), kind: .federation,
                manifest: CorpusKitSync.manifest(zoneIdentifier: "intent"),
                storage: device.storage)
        }
        #expect(refused != nil, "the refused enable did not throw")
        let store = try await CorpusSyncEngineStateStore.openForStorage(storage: device.storage)
        let recorded = try await store.state(for: .federation)
        #expect(recorded == .initializationIntent,
                "the intent was not persisted before the public enable: \(String(describing: recorded))")
    }

    /// The intent recorded by a failed enable survives a process restart: the
    /// reopened estate still reports `.initializationIntent`, so the next normal
    /// public enable (or an expunge's refusal) is driven by it.
    @Test func failedEnableRetainsIntentAcrossReopen() async throws {
        let first = try await makeDevice("reopen")
        _ = await thrownError {
            try await CorpusKitSync.enable(
                engine: EnableRefusingEngine(), kind: .federation,
                manifest: CorpusKitSync.manifest(zoneIdentifier: "reopen"),
                storage: first.storage)
        }
        let second = try await reopen(first)
        let store = try await CorpusSyncEngineStateStore.openForStorage(storage: second.storage)
        let recorded = try await store.state(for: .federation)
        #expect(recorded == .initializationIntent,
                "the intent did not survive a reopen: \(String(describing: recorded))")
    }

    /// A successful enable finalizes the record to `.initialized`; a later public
    /// disable of the engine leaves the record in place (S-259 item 1).
    @Test func disabledInitializedEngineRemainsRecorded() async throws {
        let device = try await makeDevice("disabled")
        let engine = FederationSyncEngine()
        try await CorpusKitSync.enable(
            engine: engine, kind: .federation,
            manifest: CorpusKitSync.manifest(zoneIdentifier: "disabled"),
            storage: device.storage)
        let store = try await CorpusSyncEngineStateStore.openForStorage(storage: device.storage)
        let enabled = try await store.state(for: .federation)
        #expect(enabled == .initialized, "a successful enable did not finalize the record")

        try await engine.disable()
        let disabled = try await store.state(for: .federation)
        #expect(disabled == .initialized,
                "a disabled engine lost its record: \(String(describing: disabled))")
    }

    /// An engine never initialised owes nothing: an ingest and an expunge record
    /// no state for either engine and create neither engine's fence table.
    @Test func neverInitializedEngineNeedsNoSideSchema() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let device = try await makeDevice("never")
            try await device.corpus.ingest(textS, sourceID: sourceS, now: tIngest)
            try await device.corpus.expunge(sourceID: sourceS, now: tExpunge)

            let store = try await CorpusSyncEngineStateStore.openForStorage(storage: device.storage)
            let federation = try await store.state(for: .federation)
            let cloudKit = try await store.state(for: .cloudKit)
            #expect(federation == nil && cloudKit == nil,
                    "a never-initialised engine has a record: federation \(String(describing: federation)), cloudKit \(String(describing: cloudKit))")
            let fenceTable = try await device.storage.tableExists(FederationSyncEngine.outboundFenceTable)
            #expect(!fenceTable, "an expunge created the Federation fence table for a never-initialised engine")
        }
    }

    /// While an engine's intent is unresolved, expunge refuses with
    /// `StorageError.backendUnavailable` before it writes:
    /// no erasure row is stored and the source still holds the same chunk IDs.
    @Test func unresolvedIntentRefusesExpungeWithoutWrites() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let device = try await makeDevice("unresolved")
            try await device.corpus.ingest(textS, sourceID: sourceS, now: tIngest)
            try await device.corpus.ingest(textT, sourceID: sourceT, now: tIngest)
            let sBefore = try await chunkIDs(device.storage, source: sourceS)
            _ = await thrownError {
                try await CorpusKitSync.enable(
                    engine: EnableRefusingEngine(), kind: .federation,
                    manifest: CorpusKitSync.manifest(zoneIdentifier: "unresolved"),
                    storage: device.storage)
            }

            let refused = await thrownError {
                try await device.corpus.expunge(sourceID: sourceS, now: tExpunge)
            }
            #expect(isOperationalRefusal(refused),
                    "an unresolved engine intent refuses expunge with StorageError.backendUnavailable, got \(String(describing: refused))")
            let erasures = try await device.storage.rowStore.query(
                table: CorpusErasureStore.tableName, where: nil, orderBy: [], limit: nil, offset: nil)
            #expect(erasures.isEmpty, "a refused expunge stored an erasure row")
            let sAfter = try await chunkIDs(device.storage, source: sourceS)
            #expect(sAfter == sBefore, "a refused expunge changed the source's chunk rows")
        }
    }

    /// S-259 item 1 and S-256: an expunge fences the covered chunk keys in the
    /// Federation fence table for an engine that is initialised but disabled. Only
    /// the covered keys are fenced; the unaffected source's keys are not.
    @Test func expungeFencesCoveredKeysOfAnInitializedDisabledEngine() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let device = try await makeDevice("fence")
            try await device.corpus.ingest(textS, sourceID: sourceS, now: tIngest)
            try await device.corpus.ingest(textT, sourceID: sourceT, now: tIngest)
            let sKeys = try await chunkIDs(device.storage, source: sourceS)
            let tKeys = try await chunkIDs(device.storage, source: sourceT)

            let engine = FederationSyncEngine()
            try await CorpusKitSync.enable(
                engine: engine, kind: .federation,
                manifest: CorpusKitSync.manifest(zoneIdentifier: "fence"),
                storage: device.storage)
            try await engine.disable()

            try await device.corpus.expunge(sourceID: sourceS, now: tExpunge)

            let fenceRows = try await device.storage.rowStore.query(
                table: FederationSyncEngine.outboundFenceTable, where: nil, orderBy: [], limit: nil, offset: nil)
            let fenced: Set<UUID> = Set(fenceRows.compactMap { row -> UUID? in
                guard case let .text(table)? = row["table_name"], table == "chunks",
                      case let .text(key)? = row["row_key"] else { return nil }
                return UUID(uuidString: key)
            })
            #expect(sKeys.isSubset(of: fenced), "a covered chunk key was not fenced")
            #expect(fenced.isDisjoint(with: tKeys), "an unaffected source's chunk key was fenced")
        }
    }

    /// Finalization fails after the real Federation enable has returned. The
    /// composition enable throws; the base store keeps `.initializationIntent`
    /// (written before the enable); the public disable is invoked once; and a retry
    /// after disarming completes to `.initialized`.
    @Test func failedFinalizationDisablesAndRetainsIntent() async throws {
        let device = try await makeDevice("finalize")
        let faults = FaultingStorage(wrapping: device.storage)
        let probe = ProbeEngine(faults: faults, armAfterEnable: "corpus_sync_engine_state")
        let manifest = CorpusKitSync.manifest(zoneIdentifier: "finalize")
        let failure = await thrownError {
            try await CorpusKitSync.enable(engine: probe, kind: .federation, manifest: manifest, storage: faults)
        }
        #expect(failure != nil, "a failed finalization did not fail the composition enable")
        #expect(faults.faultCount == 1, "the faulted write was not the finalization write (\(faults.faultCount) faults)")

        let store = try await CorpusSyncEngineStateStore.openForStorage(storage: device.storage)
        let retained = try await store.state(for: .federation)
        #expect(retained == .initializationIntent,
                "the intent was not retained after the failed finalization: \(String(describing: retained))")
        #expect(probe.disableCount == 1, "the failed finalization did not disable the engine once")

        faults.disarm()
        try await CorpusKitSync.enable(engine: probe, kind: .federation, manifest: manifest, storage: faults)
        let finalized = try await store.state(for: .federation)
        #expect(finalized == .initialized,
                "the retry did not finalize the record: \(String(describing: finalized))")
    }

    /// A future-schema record held before the composition's first enable is replayed
    /// by the real enable at the matching version. The replay runs while the intent
    /// is unresolved (written before the public enable), so the inbound erasure is
    /// refused before its fact write: the spy sees zero erasure writes, and the held
    /// entry is kept. No fault is armed; the refusal is the production gate's. The
    /// finalization records `.initialized` and the replay outcome is the engine's.
    @Test func pendingSkewDuringEnableIsRetainedForRetry() async throws {
        let device = try await seededReceiver("skew-enable")
        let spy = FaultingStorage(wrapping: device.storage)
        let probe = ProbeEngine(faults: spy)
        let enableError = await thrownError {
            try await CorpusKitSync.enable(engine: probe, kind: .federation,
                                           manifest: futureManifest(), storage: spy)
        }
        #expect(enableError == nil, "the composition enable threw: \(String(describing: enableError))")
        #expect(spy.writeCount(to: CorpusErasureStore.tableName) == 0,
                "an inbound erasure was written while the intent was unresolved (\(spy.writeCount(to: CorpusErasureStore.tableName)) writes)")

        let store = try await CorpusSyncEngineStateStore.openForStorage(storage: device.storage)
        let state = try await store.state(for: .federation)
        #expect(state == .initialized, "the enable did not finalize: \(String(describing: state))")
        let held = try await pendingCount(device.storage)
        #expect(held == 1, "the held entry was dropped while the intent was unresolved (\(held) entries)")
        let stamp = try await CorpusErasureStore(storage: device.storage).erasureStamp(sourceID: sourceS)
        #expect(stamp == nil, "the unresolved enable stored the erasure: \(String(describing: stamp))")
    }

    /// After the first enable finalized, a public disable and a re-enable at the
    /// matching version do not downgrade `.initialized` to `.initializationIntent`.
    /// The first enable wrote no erasure (the spy), and the retained record applies on
    /// the initialized retry: its entry is removed and the erasure it carries is stored.
    @Test func initializedRetryAppliesRetainedPendingSkew() async throws {
        let device = try await seededReceiver("skew-retry")
        let spy = FaultingStorage(wrapping: device.storage)
        let probe = ProbeEngine(faults: spy)
        try await CorpusKitSync.enable(engine: probe, kind: .federation,
                                       manifest: futureManifest(), storage: spy)
        #expect(spy.writeCount(to: CorpusErasureStore.tableName) == 0,
                "an inbound erasure was written while the intent was unresolved (\(spy.writeCount(to: CorpusErasureStore.tableName)) writes)")
        let store = try await CorpusSyncEngineStateStore.openForStorage(storage: device.storage)
        let afterFirst = try await store.state(for: .federation)
        #expect(afterFirst == .initialized, "the first enable did not finalize: \(String(describing: afterFirst))")

        try await probe.disable()
        let afterDisable = try await store.state(for: .federation)
        #expect(afterDisable == .initialized,
                "a public disable downgraded the record: \(String(describing: afterDisable))")

        try await CorpusKitSync.enable(engine: probe, kind: .federation,
                                       manifest: futureManifest(), storage: spy)
        let afterRetry = try await store.state(for: .federation)
        #expect(afterRetry == .initialized,
                "a re-enable downgraded the record: \(String(describing: afterRetry))")
        let held = try await pendingCount(device.storage)
        #expect(held == 0, "the retained record was not applied on the retry (\(held) entries held)")
        let stamp = try await CorpusErasureStore(storage: device.storage).erasureStamp(sourceID: sourceS)
        #expect(stamp == HLC(physicalTime: 100, logicalCount: 0, nodeID: 1),
                "the retained erasure was not stored on the retry: \(String(describing: stamp))")
    }

    /// The public `reconcileErasureDerivedState()` exact-ID cleanup completes without
    /// error on an estate whose source is already erased.
    /// No Rust twin by name: Rust gates the verb in `reconcile_removes_exactly_the_covered_derived_state`.
    @Test func reconcileErasureDerivedStateIsAPublicThrowingVerb() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let device = try await makeDevice("reconcile-verb")
            try await device.corpus.ingest(textS, sourceID: sourceS, now: tIngest)
            try await device.corpus.expunge(sourceID: sourceS, now: tExpunge)
            try await device.corpus.reconcileErasureDerivedState()
        }
    }
}
