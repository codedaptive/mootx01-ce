// ExpungeIntegritySweepTests+CrashWindow.swift
//
// ExpungeIntegritySweepTests: S3 (locusOnly crash window) and S4 (orphaned distillation
// lane entry) (suite declared in ExpungeIntegritySweepTests.swift).

import Testing
import Foundation
import CorpusKit
import SynapseKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import GeniusLocusKitTestSupport
@testable import LocusKit
@testable import GeniusLocusKit

extension ExpungeIntegritySweepTests {

    // MARK: - S3: locusOnly crash-window — audit gap closed even without cross-kit stores

    /// Seeds a crash-window tombstoned row on a locusOnly estate (no Corpus,
    /// no VectorStore registered). The sweep finds the row, the re-delete step
    /// is a no-op (nothing to delete from), and the row is sealed with a
    /// synthetic expungeOrphan audit. remediatedCount == 1.
    ///
    /// This mirrors the locusOnly expunge happy path: no cross-kit stores →
    /// delete closure returns immediately → seal runs → audit gap closed.
    @Test
    func sweepLocusOnlyClosesAuditGapWithNoVectorStore() async throws {
        let (kit, handle) = try await provisionLocusOnlyEstate()
        defer { Task { try? await kit.close(handle) } }

        let rowID = try await seedCrashWindow(
            kit: kit, handle: handle, content: "s3 locusOnly crash window")

        // Run sweep on locusOnly estate.
        let result = try await kit.runExpungeIntegritySweep(
            handle, now: Self.now.addingTimeInterval(1))

        // No corpus/VectorStore → re-delete is a no-op → remediatedCount == 1.
        #expect(result.remediatedCount == 1,
                "locusOnly sweep must close the audit gap (remediatedCount == 1); got \(result)")
        #expect(result.orphanedCount == 0,
                "orphanedCount must be zero for locusOnly estate; got \(result)")
        #expect(result.perRowErrors.isEmpty,
                "no per-row errors expected for locusOnly sweep; got \(result.perRowErrors)")

        // Verify: audit trail now has an expungeOrphan event.
        let estate = try await kit.estate(for: handle)
        let trail = try await estate.auditTrail(rowID: rowID)
        let orphanCount = trail.filter { $0.verb == "expungeOrphan" }.count
        #expect(
            orphanCount == 1,
            "exactly one expungeOrphan audit must exist after locusOnly sweep; trail verbs: \(trail.map(\.verb))"
        )
    }

    // MARK: - S4: sweep re-delete removes orphaned distillation-features-v1 lane entry

    /// Three-sentence content is fingerprinted (writes a distillation-features-v1
    /// lane entry in the VectorStore), then the process crashes between step 1
    /// (LocusKit tombstone) and step 2 (cross-kit delete). The lane entry
    /// survives the crash window. The integrity sweep's re-delete must now
    /// scrub the distillation lane in addition to the corpus-model lane.
    ///
    /// Parity with Rust S4: `s4_sweep_remediates_orphaned_distillation_lane_entry`.
    @Test
    func sweepRemediatesOrphanedDistillationLaneEntry() async throws {
        let (kit, handle) = try await provisionGLKEstate()
        defer { Task { try? await kit.close(handle) } }

        // Three-sentence content with repeated named entity ("Rhenium") so
        // the matrix path (≥3 sentences) produces a non-zero structural
        // fingerprint — which makes writeStructuralFingerprint write a
        // distillation-features-v1 VectorStore lane entry keyed by drawer id.
        // Same content style as Rust S4 (proven non-zero fingerprint via the
        // default extractor).
        let content = "Batch S4 used Rhenium wire. Tests on Rhenium passed. Labs shipped Rhenium early."
        let drawer = try await kit.capture(
            handle, captureFrame(content: content), mode: .impatient, now: Self.now)

        // Write the structural fingerprint lane entry.
        let written = try await kit.writeStructuralFingerprint(
            handle: handle, drawerID: drawer.id, content: content, now: Self.now)
        #expect(written, "writeStructuralFingerprint must write a lane entry for the fixture")

        // Verify the lane entry exists before the crash window.
        let vectorStore = try #require(
            await kit.vectorStores[handle],
            "a .glk estate must have a registered VectorStore")
        let laneBefore = try await vectorStore.getVector(
            itemID: drawer.id, modelID: GeniusLocusKit.distillationLaneModelID)
        #expect(
            laneBefore != nil,
            "distillation-features-v1 lane entry must exist after distillation"
        )

        // Crash-window: tombstone WITHOUT sealing any audit event.
        // step 1 (LocusKit storage expunge) runs; step 2 (cross-kit delete)
        // and step 3 (audit seal) never execute — the lane entry survives.
        let estate = try await kit.estate(for: handle)
        let _ = try await estate.expungeReturningUnsealedEvent(
            rowID: drawer.id,
            reason: "crash-window-sim-s4",
            confirmation: true,
            now: Self.now
        )

        // Lane entry must STILL exist after the crash window (step 2 never ran).
        let laneMid = try await vectorStore.getVector(
            itemID: drawer.id, modelID: GeniusLocusKit.distillationLaneModelID)
        #expect(
            laneMid != nil,
            "lane entry must survive the crash-window (step 2 never ran)"
        )

        // Run the sweep. With the fix the re-delete block now scrubs the
        // distillation lane BEFORE attempting the corpus-model lane delete.
        let sweepNow = Self.now.addingTimeInterval(1)
        let result = try await kit.runExpungeIntegritySweep(handle, now: sweepNow)

        #expect(
            result.remediatedCount == 1,
            "sweep must remediate the crash-window row; got \(result)"
        )
        #expect(
            result.orphanedCount == 0,
            "no rows should remain un-remediated; got \(result)"
        )
        #expect(
            result.perRowErrors.isEmpty,
            "no per-row errors expected; got \(result.perRowErrors)"
        )

        // Distillation lane entry must be gone after the sweep's re-delete.
        let laneAfter = try await vectorStore.getVector(
            itemID: drawer.id, modelID: GeniusLocusKit.distillationLaneModelID)
        #expect(
            laneAfter == nil,
            "distillation-features-v1 lane entry must be scrubbed by the sweep re-delete"
        )
    }
}
