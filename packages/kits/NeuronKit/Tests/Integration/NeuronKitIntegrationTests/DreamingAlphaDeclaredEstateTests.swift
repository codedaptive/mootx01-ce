import Foundation
import GeniusLocusKit
import struct GeniusLocusKit.ProposeFrame
import LocusKit
import NeuronKit
import PersistenceKit
import PersistenceKitInMemory
import Testing

// Twins: rust/tests/integration/dreaming_alpha_declared_estate.rs.
// Real GLK recall/queue + production dreaming reader/sink + Locus tunnel rows.
private let cycleNow = Date(timeIntervalSince1970: 1_700_000_000)

/// Observes calls without replacing any estate write. Every protocol method
/// forwards to the production adapter, including OMEGA and audit markers.
private actor ObservedEstateSink: DreamingProposalSink {
    let base: EstateDreamingSink
    private(set) var batches: [[DreamTunnelPair]] = []
    private(set) var retiredIDs: [String] = []
    private(set) var proposals = 0

    init(kit: GeniusLocusKit, handle: EstateHandle) {
        base = EstateDreamingSink(handle: handle, kit: kit)
    }

    func propose(_ frame: ProposeFrame, now: Date) async throws {
        proposals += 1
        try await base.propose(frame, now: now)
    }

    func writeDreamedTunnels(_ pairs: [DreamTunnelPair], changedBy: String, now: Date) async throws {
        batches.append(pairs)
        try await base.writeDreamedTunnels(pairs, changedBy: changedBy, now: now)
    }

    func recordCycleDiary(_ entry: DiaryEntry, now: Date) async throws {
        try await base.recordCycleDiary(entry, now: now)
    }

    func pruneRecallTraces(olderThan cutoff: Date) async throws -> Int {
        try await base.pruneRecallTraces(olderThan: cutoff)
    }

    func retireTunnel(id: String, changedBy: String, now: Date) async throws {
        retiredIDs.append(id)
        try await base.retireTunnel(id: id, changedBy: changedBy, now: now)
    }

    func dreamCycleWillStart(sessionID: String, now: Date) async {
        await base.dreamCycleWillStart(sessionID: sessionID, now: now)
    }

    func dreamCycleDidEnd(sessionID: String, now: Date) async {
        await base.dreamCycleDidEnd(sessionID: sessionID, now: now)
    }
}

@Suite("ALPHA declared suppression through a real estate")
struct DreamingAlphaDeclaredEstateTests {
    private func withEstate(
        drawers: Int,
        _ body: (GeniusLocusKit, EstateHandle, [String]) async throws -> Void
    ) async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "alpha-declared-integration")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: cycleNow)
        let handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(),
            now: cycleNow)
        do {
            var ids: [String] = []
            for index in 0..<drawers {
                let drawer = try await kit.capture(handle, CaptureFrame(
                    content: "alpha estate drawer \(index)", channel: .typed,
                    room: "alpha-estate", latticeAnchor: .udc("547"),
                    addedBy: "integration", embeddingModelID: "test-model-v1"
                ), now: cycleNow)
                ids.append(drawer.id)
            }
            try await body(kit, handle, ids)
        } catch {
            try await kit.close(handle)
            await storage.close()
            throw error
        }
        try await kit.close(handle)
        await storage.close()
    }

    /// Recall at `cycleNow`, so its traces fall inside the cycle's reward
    /// window; none is marked used, so every evidence reward is 0. These tests
    /// depend on the real co-recall queue: zero reward and baseline zero give
    /// confidence 0.5, with an independently exercised attempts gate. No
    /// wall-clock wait or injected queue is involved.
    private func coRecall(_ kit: GeniusLocusKit, _ handle: EstateHandle, ids: [String]) async throws {
        let request = GLKRecallRequest(
            frame: RecallFrame(filterChain: [.currentlyBelieve], limit: 10),
            mode: .locusOnly, scoring: .raw, limit: 10,
            fallback: .failClosed, origin: .external
        )
        let result = try await kit.recall(handle, request, now: cycleNow)
        #expect(Set(result.drawers.map(\.id)) == Set(ids))
    }

    private func pairKey(_ a: String, _ b: String) -> String {
        [a, b].sorted().joined(separator: "|")
    }

    private func keys(_ pairs: [DreamTunnelPair]) -> Set<String> {
        Set(pairs.map { pairKey($0.sourceDrawerID, $0.targetDrawerID) })
    }

    private func daemon(_ kit: GeniusLocusKit, _ handle: EstateHandle, _ sink: ObservedEstateSink, attempts: Int) -> DreamingDaemon {
        DreamingDaemon(
            reader: EstateDreamingReader(handle: handle, kit: kit), sink: sink,
            policyStore: InMemoryDreamingPolicyStore(),
            policy: DreamingPolicy(minSuccessRate: 0, minConfidence: 0.5, minAttempts: attempts)
        )
    }

    private func expectDeclaredSuppression(retired: Bool) async throws {
        try await withEstate(drawers: 4) { kit, handle, ids in
            // Reverse the declared endpoints: suppression is an unordered pair.
            let declared = try await kit.captureTunnel(handle, TunnelCaptureFrame(
                sourceWing: "w", sourceRoom: "alpha-estate", targetWing: "w", targetRoom: "alpha-estate",
                label: "declared", addedBy: "user", sourceDrawerId: ids[1], targetDrawerId: ids[0], kind: .references
            ), now: cycleNow)
            if retired {
                try await kit.retireTunnel(in: handle, id: declared.id, changedBy: "user", now: cycleNow)
            }
            let before = try #require(try await kit.allTunnels(in: handle).first { $0.id == declared.id })
            #expect(!before.isDreamed && before.isRetired == retired)
            let sink = ObservedEstateSink(kit: kit, handle: handle)
            let engine = daemon(kit, handle, sink, attempts: 1)
            try await coRecall(kit, handle, ids: ids)
            let report = try await engine.triggerDreamingCycle(now: cycleNow, sessionID: "declared-alpha")

            // Four recalled drawers yield six distinct pairs. Only the declared
            // pair is suppressed; these five explicit controls must be written.
            let expected = Set([
                pairKey(ids[0], ids[2]), pairKey(ids[0], ids[3]),
                pairKey(ids[1], ids[2]), pairKey(ids[1], ids[3]), pairKey(ids[2], ids[3]),
            ])
            #expect(report.candidatesConsidered == 6)
            #expect(report.suppressedDuplicates == 1)
            #expect(report.belowThreshold == 0)
            #expect(report.dreamedTunnelPairs.count == 5)
            #expect(keys(report.dreamedTunnelPairs) == expected)
            #expect(report.proposalsEmitted.isEmpty)
            let batches = await sink.batches
            #expect(batches.count == 1)
            #expect(batches.flatMap { $0 }.count == 5)
            #expect(keys(batches.flatMap { $0 }) == expected)
            #expect(await sink.proposals == 0)
            let rows = try await kit.allTunnels(in: handle)
            #expect(rows.count == 6)
            #expect(rows.first { $0.id == declared.id } == before)
            let dreamed = rows.filter(\.isDreamed)
            #expect(dreamed.count == 5)
            let storedKeys = Set(try dreamed.map { row in
                pairKey(try #require(row.sourceDrawerId), try #require(row.targetDrawerId))
            })
            #expect(storedKeys == expected)
        }
    }

    @Test func declaredTunnelBlocksAlphaThroughEstate() async throws {
        try await expectDeclaredSuppression(retired: false)
    }

    @Test func retiredDeclaredTunnelBlocksAlphaThroughEstate() async throws {
        try await expectDeclaredSuppression(retired: true)
    }

    @Test func dreamedTunnelRetiredByOmegaIsUnretiredUnderSameIdByGatedCoRecall() async throws {
        try await withEstate(drawers: 2) { kit, handle, ids in
            let pair = DreamTunnelPair(sourceDrawerID: ids[0], targetDrawerID: ids[1])
            try await EstateDreamingSink(handle: handle, kit: kit).writeDreamedTunnels(
                [pair], changedBy: "dreaming-daemon", now: cycleNow
            )
            let original = try #require(try await kit.allTunnels(in: handle).first)
            let active = try await kit.allActiveTunnels(in: handle)
            #expect(active.map(\.id) == [original.id])
            #expect(original.isDreamed && !original.isRetired)
            let sink = ObservedEstateSink(kit: kit, handle: handle)
            let engine = daemon(kit, handle, sink, attempts: 2)

            // No recall has happened: actual OMEGA must retire this stored row.
            let omega = try #require(try await engine.runOmegaCycle(now: cycleNow))
            #expect(omega.candidatesConsidered == 1 && omega.suppressedDuplicates == 0)
            #expect(await sink.retiredIDs == [original.id])
            let retired = try await kit.allTunnels(in: handle)
            #expect(retired.count == 1 && retired.first?.id == original.id && retired.first?.isRetired == true)

            // One real co-recall is below the attempts gate; it cannot revive.
            try await coRecall(kit, handle, ids: ids)
            let first = try await engine.triggerDreamingCycle(now: cycleNow.addingTimeInterval(1), sessionID: "alpha-before-gate")
            #expect(first.candidatesConsidered == 1 && first.belowThreshold == 1)
            #expect(first.suppressedDuplicates == 0 && first.dreamedTunnelPairs.isEmpty)
            #expect(await sink.batches.isEmpty)
            let stillRetired = try await kit.allTunnels(in: handle)
            #expect(stillRetired.count == 1 && stillRetired.first?.id == original.id && stillRetired.first?.isRetired == true)

            // The second real queue event clears the same daemon's gate. Read
            // the estate back: success means same ID, retired cleared, no row2.
            try await coRecall(kit, handle, ids: ids)
            let second = try await engine.triggerDreamingCycle(now: cycleNow.addingTimeInterval(2), sessionID: "alpha-after-gate")
            #expect(second.candidatesConsidered == 1 && second.belowThreshold == 0 && second.suppressedDuplicates == 0)
            #expect(second.dreamedTunnelPairs.count == 1)
            #expect(keys(second.dreamedTunnelPairs) == Set([pairKey(ids[0], ids[1])]))
            let batches = await sink.batches
            #expect(batches.count == 1 && batches.flatMap { $0 }.count == 1)
            #expect(keys(batches.flatMap { $0 }) == Set([pairKey(ids[0], ids[1])]))
            #expect(await sink.proposals == 0)
            let revived = try await kit.allTunnels(in: handle)
            #expect(revived.count == 1)
            #expect(revived.first?.id == original.id)
            #expect(revived.first?.isDreamed == true && revived.first?.isRetired == false)
        }
    }
}
