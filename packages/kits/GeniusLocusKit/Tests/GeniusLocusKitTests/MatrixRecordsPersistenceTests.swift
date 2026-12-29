// MatrixRecordsPersistenceTests.swift
// Matrix snapshot persistence on SQLite: load and fold forward, staged generations.
// Design notes are in HydrateRoundTripTests.swift.

import Testing
import Foundation
import SubstrateTypes
import LocusKit
import SynapseKit
import PersistenceKitSQLite
@testable import GeniusLocusKit

// MARK: - Matrix snapshot persistence (on-disk SQLite, load-and-fold-forward)

/// Verifies the matrix tier is PERSISTED to its SQLite table and, on the next
/// launch, LOADED and folded forward over only the audit tail — never recomputed
/// from the whole log on every launch. The store is exercised against a REAL
/// SQLite backend so the primitive read-back path (BLOB→.blob, INTEGER→.int) is
/// covered, not just the InMemory backend that preserves semantic TypedValues.
@Suite("GLK matrix record persistence", .scratchDirectory)
struct MatrixRecordsPersistenceTests {

    /// First rebuild persists a snapshot; the row is present on disk afterwards,
    /// and a second rebuild (after more captures) loads it and folds the tail
    /// forward to a tier cell-for-cell equal to a from-scratch full rebuild.
    @Test
    func rebuildPersistsSnapshotAndLoadsForward() async throws {
        let owner = OwnerCredentials(ownerIdentifier: "owner-matrix-persist-1")
        let (sqlite, url) = try makeHydrateSQLiteStorage()
        defer { removeSQLiteFiles(at:url) }

        _ = try await LocusKit.Estate.create(storage: sqlite, owner: owner, now: fixedReferenceTime)
        let kit = GeniusLocusKit()
        // open(storage:owner:) backs the estate with this SQLite directly, so
        // storages[handle] is SQLite and the snapshot store writes/reads real rows.
        // Temp-dir SQLite counts as durable, so the backend-keyed default
        // would mint into the real login keychain — keep test identities in
        // memory.
        let handle = try await kit.open(
            storage: sqlite, owner: owner,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: fixedReferenceTime)

        // ── First wave of captures, then the cold-start rebuild (persists) ──────
        for i in 0..<3 {
            _ = try await kit.capture(handle, CaptureFrame(
                content: "matrix snapshot persistence row \(i)",
                channel: .typed,
                room: "matrix-persist",
                latticeAnchor: .udc("000"),
                addedBy: "persist-test",
                embeddingModelID: "test-model-v1"
            ), now: hydrateReferenceTime.addingTimeInterval(TimeInterval(i)))
        }
        try await kit.rebuildDerivedAccelerators(for: handle, now: hydrateReferenceTime)

        // The snapshot row must now exist on disk and reflect the 3 captures.
        let store = MatrixRecordStore(storage: sqlite)
        let persisted = try await store.load(estateID: handle.estateUUID)
        #expect(persisted != nil)
        #expect(persisted?.liveRowCount == 3)

        // ── Second wave, then a rebuild that LOADS the snapshot + folds forward ──
        for i in 3..<5 {
            _ = try await kit.capture(handle, CaptureFrame(
                content: "matrix snapshot persistence row \(i)",
                channel: .typed,
                room: "matrix-persist",
                latticeAnchor: .udc("000"),
                addedBy: "persist-test",
                embeddingModelID: "test-model-v1"
            ), now: hydrateReferenceTime.addingTimeInterval(TimeInterval(i)))
        }
        try await kit.rebuildDerivedAccelerators(for: handle, now: hydrateReferenceTime)

        // The registered tier must equal a from-scratch full rebuild of the whole
        // audit log — proving load+fold-forward is exact, not an approximation.
        // The oracle must use the SAME eventTime map the hydration path builds:
        // the temporal (T) matrix keys off eventTime, not the capture HLC,
        // so a no-map fullRebuild would fold on the wrong clock and
        // diverge by sub-ms eventTime/HLC rounding.
        let registered = await kit.matrixTiers[handle]
        let fullLog = try await kit.auditLog(for: handle)
        let oracleEstate = try await kit.estate(for: handle)
        let oracleDrawers = try await oracleEstate.allDrawers()
        var oracleEventTimes: [UUID: Int64] = [:]
        for d in oracleDrawers where !d.id.isEmpty {
            if let rowUUID = UUID(uuidString: d.id) {
                oracleEventTimes[rowUUID] = EpochMillis.from(d.eventTime)
            }
        }
        var fromScratch = MatrixTier.fullRebuild(from: fullLog, eventTimes: oracleEventTimes)
        // S4-C: hydration also computes the decayed O/T projections at the
        // pass clock — mirror them on the oracle so the equality covers the
        // projections too (a stronger invariant than counts alone).
        let decayNowMs = EpochMillis.from(hydrateReferenceTime)
        fromScratch.coOccurrenceDecayed = MatrixTier.decayedCoOccurrence(
            from: fullLog, nowMs: decayNowMs)
        fromScratch.temporalCausalityDecayed = MatrixTier.rebuildTemporal(
            from: fullLog, eventTimes: oracleEventTimes, decayNowMs: decayNowMs)
            .temporalCausalityDecayed
        fromScratch.decayedAsOfMs = decayNowMs
        #expect(registered == fromScratch)
        #expect(registered?.liveRowCount == 5)

        // The persisted snapshot must have advanced to the 5-capture state too.
        let persisted2 = try await store.load(estateID: handle.estateUUID)
        #expect(persisted2?.liveRowCount == 5)
        #expect(persisted2 == fromScratch)

        // Admission failure must preserve the serving generation; closing this
        // worker fences subsequent work without touching the valid records.
        let generation = try await store.activeGeneration(estateID: handle.estateUUID)
        let worker = MatrixRefreshWorker(storage: sqlite, estateID: handle.estateUUID)
        _ = try await worker.request(now: hydrateReferenceTime, frozen: false,
            limits: .init(auditEvents: 1), publish: { _ in })
        do {
            _ = try await worker.wait()
            Issue.record("over-budget refresh was not deferred")
        } catch MatrixRecordError.workingSetLimit {}
        #expect(try await worker.status().phase == .deferred)
        #expect(try await store.activeGeneration(estateID: handle.estateUUID) == generation)
        await worker.close()
        await #expect(throws: CancellationError.self) {
            _ = try await worker.request(now: hydrateReferenceTime, frozen: false, limits: .init(), publish: { _ in })
        }
        try await kit.close(handle)
        await sqlite.close()
    }

    @Test
    func stagedGenerationIsInvisibleAndCalibrationSurvivesPublication() async throws {
        let (sqlite, url) = try makeHydrateSQLiteStorage()
        defer { removeSQLiteFiles(at:url) }
        let store = MatrixRecordStore(storage: sqlite), estateID = UUID()
        try await store.prepare()
        _ = try await store.recordCalibration(estateID: estateID, modelID: "test",
            confidence: 0.8, outcome: .success, now: hydrateReferenceTime)
        let before = try await store.loadCalibration(estateID: estateID)
        let tier = MatrixTier()
        try await store.stage(estateID: estateID, tier: tier, generation: "ready", now: hydrateReferenceTime)
        #expect(try await store.load(estateID: estateID) == nil)
        try await store.publish(estateID: estateID, generation: "ready", expected: nil)
        #expect(try await store.load(estateID: estateID) == tier)
        #expect(try await store.loadCalibration(estateID: estateID) == before)
        do {
            try await store.publish(estateID: estateID, generation: "absent", expected: "ready")
            Issue.record("incomplete generation was published")
        } catch {}
        #expect(try await store.activeGeneration(estateID: estateID) == "ready")
        await sqlite.close()
    }
}
