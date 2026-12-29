// ConflictProjectionSweepTests+EstateSeam.swift
// ConflictProjectionSweepTests: the estate-level read path end to end (suite declared in ConflictProjectionSweepTests.swift).

import Testing
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateML
@testable import GeniusLocusKit

extension ConflictProjectionSweepTests {
    // MARK: - Estate seam (end-to-end read path)

    private func openEstate(
        owner: String
    ) async throws -> (GeniusLocusKit, EstateHandle, LocusKit.Estate) {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory))
        let creds = OwnerCredentials(ownerIdentifier: owner)
        _ = try await LocusKit.Estate.create(storage: storage, owner: creds, now: fixedReferenceTime)
        let handle = try await kit.open(
            storage: storage, owner: creds,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: fixedReferenceTime)
        let estate = try await kit.estate(for: handle)
        return (kit, handle, estate)
    }

    /// The full read seam: two captured drawers (same event time), two
    /// active facts on one coordinate with exclusive values → proven: 1;
    /// then an ACTIVE supersedes tunnel between the drawers converts the
    /// pair to HistoricalSuccession on the next sweep (F06 end-to-end).
    @Test func estateSweepProvesThenSupersedes() async throws {
        let (kit, handle, estate) = try await openEstate(owner: "conflict-sweep")
        let eventTime = Date(timeIntervalSince1970: 1_690_000_000)
        var drawers: [Drawer] = []
        for content in ["Employer claim one.", "Employer claim two."] {
            let frame = CaptureFrame(
                content: content,
                channel: .typed,
                room: "conflict-tests",
                latticeAnchor: LatticeAnchor(udcCode: "000"),
                addedBy: "conflict-sweep-tests",
                embeddingModelID: "test-model-v1",
                eventTime: eventTime)
            drawers.append(try await kit.capture(handle, frame, now: eventTime.addingTimeInterval(TimeInterval(drawers.count))))
        }
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        _ = try await kit.captureKGFact(
            handle, subject: "Sarah Chen C0", predicate: "Employer",
            object: "Acme Robotics", sourceDrawerID: drawers[0].id, now: now)
        _ = try await kit.captureKGFact(
            handle, subject: "Sarah Chen C0", predicate: "Employer",
            object: "Beta Corp", sourceDrawerID: drawers[1].id, now: now)

        let first = try await kit.conflictProjectionSweep(in: handle)
        #expect(first.diagnostics.scanned == 2)
        #expect(first.diagnostics.projected == 2)
        #expect(first.pairsEvaluated == 1)
        #expect(first.counts.provenContradiction == 1)
        #expect(first.proven.first?.outcome.reasons.contains(.valuesExclusive) == true)

        // Accepted supersession: file an ACTIVE supersedes tunnel between
        // the two source drawers, then re-sweep.
        let names = try await estate.resolveNodeNames(
            parentNodeIds: [drawers[0].parentNodeId, drawers[1].parentNodeId])
        let aNames = try #require(names[drawers[0].parentNodeId])
        let bNames = try #require(names[drawers[1].parentNodeId])
        _ = try await estate.capture(TunnelCaptureFrame(
            sourceWing: aNames.wing,
            sourceRoom: aNames.room,
            targetWing: bNames.wing,
            targetRoom: bNames.room,
            label: "supersession accepted in review",
            addedBy: "conflict-sweep-tests",
            sourceDrawerId: drawers[0].id,
            targetDrawerId: drawers[1].id,
            kind: .supersedes,
            originClass: .derived,
            lifecycle: .active), now: now)

        let second = try await kit.conflictProjectionSweep(in: handle)
        #expect(second.counts.provenContradiction == 0)
        #expect(second.counts.historicalSuccession == 1)
        #expect(second.historical.first?.outcome.kind == .historicalSuccession)
    }
}
