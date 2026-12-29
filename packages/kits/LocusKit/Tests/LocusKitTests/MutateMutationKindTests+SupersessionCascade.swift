// MutateMutationKindTests+SupersessionCascade.swift
// The supersession cascade tests of MutateMutationKindTests, from a contested predecessor.

import Testing
import SubstrateTypes
import Foundation
import PersistenceKit
@testable import LocusKit

extension MutateMutationKindTests {

    // MARK: - supersession cascade from a contested predecessor (LOCUSKIT_SPEC § B-2, Implicit)

    /// A capture frame in `lineage`.
    private func lineageFrame(_ content: String, lineage: UUID) -> CaptureFrame {
        CaptureFrame(
            content: content, channel: .typed, room: "r",
            latticeAnchor: LatticeAnchor(udcCode: "004"),
            addedBy: "t", embeddingModelID: "minilm-v6", lineageID: lineage)
    }

    /// Capture `v1` in `lineage` and move it to `.contested` through `mutate`.
    private func contestedPredecessor(in estate: Estate, lineage: UUID) async throws -> Drawer {
        let v1 = try await estate.capture(lineageFrame("v1", lineage: lineage), now: Date(timeIntervalSince1970: 1_700_000_000))
        try await estate.mutate(rowID: v1.id, kind: .contest, now: TestInstant.now)
        #expect(try await peek(estate, id: v1.id).state == .contested)
        return v1
    }

    /// The cascade's three effects on a contested predecessor: state is
    /// `.superseded`, the successor → predecessor `supersedes` tunnel exists,
    /// and the predecessor gained exactly one audit row (the flip).
    private func expectContestedCascade(
        _ estate: Estate, v1: Drawer, v2: Drawer, auditBefore: Int
    ) async throws {
        #expect(try await peek(estate, id: v1.id).state == .superseded,
                "contested predecessor flips to superseded")
        #expect(try await peek(estate, id: v2.id).state == .active)
        let tunnel = try #require(
            try await estate._peekTunnel(id: "supersedes:\(v2.id):\(v1.id)"),
            "cascade files a supersedes tunnel successor -> predecessor")
        #expect(tunnel.kind == .supersedes)
        #expect(tunnel.sourceDrawerId == v2.id)
        #expect(tunnel.targetDrawerId == v1.id)
        #expect(try await estate._auditEventCount(rowID: v1.id) == auditBefore + 1,
                "the flip appends exactly one audit row on the predecessor")
    }

    /// Implicit lookup (`g_state_cluster < 3`: active, pending or contested)
    /// selects this contested row; the cascade atomically supersedes it.
    @Test("capture_supersession_cascade_flips_contested_predecessor")
    func capture_supersession_cascade_flips_contested_predecessor() async throws {
        let estate = try await makeEstate()
        let lineage = UUID()
        let v1 = try await contestedPredecessor(in: estate, lineage: lineage)
        let auditBefore = try await estate._auditEventCount(rowID: v1.id)

        let v2 = try await estate.capture(lineageFrame("v2", lineage: lineage), now: Date(timeIntervalSince1970: 1_700_000_000))

        try await expectContestedCascade(estate, v1: v1, v2: v2, auditBefore: auditBefore)
    }

    /// Batch capture uses the same atomic cascade for a contested predecessor.
    @Test("capture_batch_supersession_cascade_flips_contested_predecessor")
    func capture_batch_supersession_cascade_flips_contested_predecessor() async throws {
        let estate = try await makeEstate()
        let lineage = UUID()
        let v1 = try await contestedPredecessor(in: estate, lineage: lineage)
        let auditBefore = try await estate._auditEventCount(rowID: v1.id)

        let batch = try await estate.captureBatch([lineageFrame("v2 batched", lineage: lineage)], now: Date(timeIntervalSince1970: 1_700_000_000))
        let v2 = try #require(batch.first)

        try await expectContestedCascade(estate, v1: v1, v2: v2, auditBefore: auditBefore)
    }
}
