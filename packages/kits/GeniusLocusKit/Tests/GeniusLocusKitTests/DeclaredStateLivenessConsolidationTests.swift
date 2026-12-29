// DeclaredStateLivenessConsolidationTests.swift
//
// Declared-state liveness sweep for spotlight-parse-defects-2, group G2: the
// consolidation fold-in target gate. A fold-in joins a new similar drawer into an
// existing vague item. The target must be a live vague item. The contract is
// {0,2,3}; pending is excluded per R-150. A fold-in supersedes the target's predecessor through
// `DrawerStore.mutateState(via: .supersede)`, which the row-state automaton validates.
// Admission is distinct from a successful state transition: contested
// targets reach LocusKit's supersede validation, which may refuse the write. Only
// that specific transition error counts as admission; other errors fail the test.
//
// Each raw gets its own estate. The fixture is the one ConsolidationCycleTests uses
// for its fold-in test: four near-identical bodies and two distinct ones are
// captured and consolidated, which creates a real vague item. The raw under test is
// then written into that vague item's `adjectiveBitmap` with `rowStore.update`, the
// same seed G1 and G3 use. A fifth similar body is captured, and the fold-in sweep
// is run with the same ceiling the fold-in test pins. Both pool and off-pool paths
// count target attempts (fold-ins plus distance rejections), not just writes.

import Foundation
import EngramLib
import GeniusLocusKit
import GeniusLocusKitTestSupport
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import Testing

@testable import GeniusLocusKit
@testable import LocusKit

@Suite("G2 consolidation fold-in state liveness")
struct DeclaredStateSweepConsolidationTests {
    private static let captureNow = Date(timeIntervalSince1970: 1_709_618_828)
    private let modelID = "test-model-v1"
    private static let clusterBodies = [
        "Project Falcon deadline moved to March. Falcon deploy target is the staging cluster. Maria owns the Falcon rollout checklist.",
        "Project Falcon deadline moved to March. Falcon deploy target is the staging cluster. Maria owns the Falcon rollout checklist now.",
        "Project Falcon deadline moved to March again. Falcon deploy target is the staging cluster. Maria owns the Falcon rollout checklist.",
        "Project Falcon deadline moved to March. Falcon deploy target remains the staging cluster. Maria owns the Falcon rollout checklist.",
    ]
    private static let distinctBodies = [
        "Grandmother's lasagna recipe uses fresh basil. The oven runs hot at 400 degrees. Sunday dinners start at six.",
        "The telescope needs a new focuser knob. Jupiter rises after midnight this week. Collimation drifts in cold air.",
    ]
    /// The similar body that folds into the vague item in the second sweep.
    private static let fifthBody = "Project Falcon deadline moved to March. Falcon deploy target is the staging cluster. Maria still owns the Falcon rollout checklist."

    private func provision(_ name: String) async throws -> (GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let handle = try await kit.provision(
            newDatabase: try await newEstateDatabase(storage),
            storage: storage,
            owner: OwnerCredentials(ownerIdentifier: "owner-\(name)"),
            params: EstateProvisionParams(
                estateName: name, kind: .glk, zoomWindowLow: 1, zoomWindowHigh: 10,
                frameworkProfile: "KnowledgeWork", syncMode: .none, lifetime: .ephemeral),
            embeddingModels: [.deterministic], now: Self.captureNow)
        return (kit, handle)
    }

    private func captureItem(_ body: String, kit: GeniusLocusKit, handle: EstateHandle) async throws -> String {
        let frame = CaptureFrame(
            content: body, channel: .typed, room: "inbox",
            latticeAnchor: LatticeAnchor.udc("000"), addedBy: "declared-state-sweep",
            embeddingModelID: modelID)
        return try await kit.capture(handle, frame, now: Self.captureNow).id
    }

    /// Counts attempts at the fixture's sole target, whether folded or refused
    /// by distance. The distinct source bodies can produce multiple rejections,
    /// so any positive count proves target admission.
    private func targetAttempts(targetRaw raw: Int, offPool: Bool = false, requireUnchanged: Bool = false) async throws -> Int {
        let report = try await targetSweepReport(targetRaw: raw, offPool: offPool, requireUnchanged: requireUnchanged)
        return report.foldIns + report.foldInRejections
    }

    /// Runs the fixture and returns the second sweep's report. The second sweep
    /// puts the target in the pool or leaves it younger than the minimum age,
    /// exercising both target-selection readers.
    private func targetSweepReport(targetRaw raw: Int, offPool: Bool = false, requireUnchanged: Bool = false) async throws -> ConsolidationSweepReport {
        let (kit, handle) = try await provision("G2 raw \(raw)")
        for body in Self.clusterBodies { _ = try await captureItem(body, kit: kit, handle: handle) }
        for body in Self.distinctBodies { _ = try await captureItem(body, kit: kit, handle: handle) }
        let now = Date()
        _ = try await kit.fingerprintAllDrawers(handle: handle, now: now)
        let aged = now.addingTimeInterval(91 * 86_400)
        let produced = try await kit.consolidationSweep(
            handle: handle, distillFn: GeniusLocusKit.defaultDistillFn, now: aged)
        try #require(produced == 1, "the fixture consolidates exactly the similar cluster")

        let recalled = try await kit.recall(handle, RecallFrame(
            filterChain: [], hydrationLevel: .full, ordering: .byEventTimeDesc), now: aged)
        let vagueItem = try #require(recalled.first(where: { $0.isVague }))
        let registered = await kit.storages[handle]
        let storage = try #require(registered)
        _ = try await storage.rowStore.update(
            table: "drawers",
            values: ["adjectiveBitmap": .bitmap(Int64(raw))],
            where: .eq(Column(table: "drawers", name: "id"), .text(vagueItem.id)))

        _ = try await captureItem(Self.fifthBody, kit: kit, handle: handle)
        _ = try await kit.fingerprintAllDrawers(handle: handle, now: aged.addingTimeInterval(3_600))
        // The ceiling the fold-in test pins (`foldInReconsolidation` in ConsolidationCycleTests.swift). The
        // default ceiling does not admit the combined-distillate fingerprint.
        var config = ConsolidationConfig()
        config.hammingCeiling = 90
        let sweepTime = aged.addingTimeInterval((offPool ? 10 : 92) * 86_400)
        try #require((vagueItem.filedAt > sweepTime.addingTimeInterval(-config.minimumAgeSeconds)) == offPool,
                     "the vague target must take the requested pool/off-pool path")
        let before = try await kit.estate(for: handle).getDrawers(ids: [vagueItem.id])
        let report = try await kit.consolidationSweepReport(
            handle: handle, distillFn: GeniusLocusKit.defaultDistillFn,
            now: sweepTime, config: config)
        if requireUnchanged {
            let after = try await kit.estate(for: handle).getDrawers(ids: [vagueItem.id])
            #expect(after == before, "pending target must remain unchanged on offPool=\(offPool)")
        }
        return report
    }

    /// Precondition: with the vague item at raw 0 (live), the fold-in is admitted.
    /// A failure here is a fixture problem, not a liveness result.
    @Test("G2 precondition: a live vague item admits the fold-in")
    func liveTargetFoldsIn() async throws {
        #expect(try await targetAttempts(targetRaw: 0) > 0, "raw 0 is live and must admit the fold-in")
    }

    /// The target gate admits exactly active, accepted, and contested. A later LocusKit transition
    /// refusal proves the target was attempted, not that this reader refused it.
    /// Unexpected errors remain test failures rather than counting as admission.
    // slow: all 64 raw states each run both consolidation sweeps through the pool target-selection path.
    @Test("G2: fold-in target gate admits exactly {0,2,3} across 0..<64 (pool)")
    func g2PoolVagueTargetAdmitsExactlyActiveAcceptedContested() async throws {
        try await assertFoldInTargetGateAdmitsExactlyFoldTargets(offPool: false)
    }

    // slow: all 64 raw states each run both consolidation sweeps through the off-pool target-selection path.
    @Test("G2: fold-in target gate admits exactly {0,2,3} across 0..<64 (off-pool)")
    func g2OffPoolVagueTargetAdmitsExactlyActiveAcceptedContested() async throws {
        try await assertFoldInTargetGateAdmitsExactlyFoldTargets(offPool: true)
    }

    private func assertFoldInTargetGateAdmitsExactlyFoldTargets(offPool: Bool) async throws {
        var observed = Set<Int>()
        for raw in 0..<64 {
            do {
                if try await targetAttempts(targetRaw: raw, offPool: offPool) > 0 { observed.insert(raw) }
            } catch {
                let reason = "\(error)"
                if reason.contains("illegal state transition:") && reason.contains("--supersede-->") {
                    observed.insert(raw)
                } else {
                    Issue.record("raw \(raw), offPool=\(offPool): unexpected fold-in error: \(reason)")
                }
            }
        }
        #expect(observed == Set([0, 2, 3]),
                "offPool=\(offPool); \(DeclaredStateSweepContract.diff(observed, Set([0, 2, 3])))")
    }
    @Test("K-83: a pending pool target is unchanged and the sweep completes")
    func g2PendingPoolTargetIsUnchangedAndSweepCompletes() async throws {
        let attempts = try await targetAttempts(targetRaw: 1, requireUnchanged: true)
        #expect(attempts == 0, "pending must never be a fold target")
    }

    @Test("K-83: a pending off-pool target is unchanged and the sweep completes")
    func g2PendingOffPoolTargetIsUnchangedAndSweepCompletes() async throws {
        let attempts = try await targetAttempts(targetRaw: 1, offPool: true, requireUnchanged: true)
        #expect(attempts == 0, "pending must never be a fold target")
    }

    @Test("K-83: a fold-ready active target completes one fold on both paths")
    func g2ControlFoldReadyActiveTargetCompletesOneFoldOnBothPaths() async throws {
        for offPool in [false, true] {
            let control = try await targetSweepReport(targetRaw: 0, offPool: offPool)
            #expect(control.foldIns == 1, "fold-ready control on offPool=\(offPool)")
        }
    }

    @Test("K83-SHADOW: a nearer pending vague item cannot shadow an active fold target")
    func nearerPendingVagueDoesNotShadowActiveTarget() async throws {
        let (kit, handle) = try await provision("G2 pending shadow")
        var sourceIDs = Set<String>()
        for _ in 0..<3 {
            sourceIDs.insert(try await captureItem(Self.clusterBodies[0], kit: kit, handle: handle))
        }
        let now = Date()
        let estate = try await kit.estate(for: handle)
        let registeredVectors = await kit.vectorStores[handle]
        let vectors = try #require(registeredVectors)
        // Provision already fingerprints charter hints; isolate this fixture's lane.
        for drawer in try await estate.allDrawers() where !sourceIDs.contains(drawer.id) {
            try await vectors.deleteVector(
                itemID: drawer.id, modelID: GeniusLocusKit.distillationLaneModelID)
            let rows = try await vectors.vectors(forItemID: drawer.id)
            try #require(!rows.contains(where: { $0.modelID == GeniusLocusKit.distillationLaneModelID }),
                         "only shadow fixture drawers may carry lane entries")
        }
        for id in sourceIDs {
            _ = try await kit.writeStructuralFingerprint(
                handle: handle, drawerID: id, content: Self.clusterBodies[0], now: now)
        }
        var config = ConsolidationConfig()
        config.hammingCeiling = 0
        let firstSweepAt = now.addingTimeInterval(91 * 86_400)
        let made = try await kit.consolidationSweepReport(
            handle: handle, distillFn: GeniusLocusKit.defaultDistillFn,
            now: firstSweepAt, config: config)
        try #require(made.newVagueItems == 1, "fixture needs a real vague item with three constituents")
        let initial = try await estate.activeDrawersAfter(id: nil, limit: 100)
        let active = try #require(initial.first(where: { $0.isVague }))
        let pendingID = try await captureItem(Self.clusterBodies[0], kit: kit, handle: handle)
        let candidateID = try await captureItem(Self.clusterBodies[0], kit: kit, handle: handle)
        let registered = await kit.storages[handle]
        let storage = try #require(registered)
        _ = try await storage.rowStore.update(
            table: "drawers",
            values: ["adjectiveBitmap": .bitmap(1), "operationalBitmap": .bitmap(active.operationalBitmap)],
            where: .eq(Column(table: "drawers", name: "id"), .text(pendingID)))

        // Shared cross-port vector: C=P=[1,0,0,0], A=[3,0,0,0]. Distances
        // are strictly ordered (0 < 1), and both targets are within ceiling 1.
        let near = Engram(blocks: 1, 0, 0, 0)
        let far = Engram(blocks: 3, 0, 0, 0)
        #expect(EngramLib.distance(near, near) == 0)
        #expect(EngramLib.distance(near, far) == 1)
        for (id, fingerprint) in [(candidateID, near), (pendingID, near), (active.id, far)] {
            try await vectors.addVector(
                itemID: id, engram: fingerprint,
                modelID: GeniusLocusKit.distillationLaneModelID, modelVersion: "1", filedAt: firstSweepAt)
        }
        config.hammingCeiling = 1
        let at = firstSweepAt.addingTimeInterval(91 * 86_400)
        let pendingRows = try await estate.getDrawers(ids: [pendingID])
        let pending = try #require(pendingRows.first)
        try #require(pending.isVague && pending.state == .pending)
        try #require(active.state == .active)
        let pool = try await estate.activeDrawersAfter(id: nil, limit: 100)
        let poolIDs = Set(pool.filter {
            $0.filedAt <= at.addingTimeInterval(-config.minimumAgeSeconds)
                && !$0.representedByVague && (!$0.isVague || $0.vagueLevel < config.vagueLevelCap)
        }.map(\.id))
        try #require(Set([active.id, pendingID, candidateID]).isSubset(of: poolIDs), "both vague items and the candidate must be pooled")

        let report = try await kit.consolidationSweepReport(
            handle: handle, distillFn: GeniusLocusKit.defaultDistillFn, now: at, config: config)
        #expect(report.foldIns == 1, "the farther active target must receive exactly one fold-in")
        #expect(report.foldInRejections == 0)
        #expect(report.newVagueItems == 0)
        let pendingAfter = try await estate.getDrawers(ids: [pendingID])
        #expect(pendingAfter == pendingRows, "the nearer pending vague item must be unchanged")
        let activeAfter = try await estate.getDrawers(ids: [active.id])
        #expect(activeAfter.first?.state == .superseded, "the fold must replace A, not P")
        let current = try await estate.activeDrawersAfter(id: nil, limit: 100)
        let replacement = try #require(current.first(where: { $0.isVague && $0.id != pendingID && $0.id != active.id }))
        #expect(replacement.lineageID == active.lineageID)
        let constituentIDs = try await estate.vagueConstituents(of: replacement.id)
        #expect(Set(constituentIDs) == sourceIDs.union([candidateID]))
    }

}
