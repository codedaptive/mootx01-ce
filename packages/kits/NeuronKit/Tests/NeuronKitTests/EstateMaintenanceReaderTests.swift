import Foundation
import Testing
import GeniusLocusKit
@testable import NeuronKit

private let captureNow = Date(timeIntervalSince1970: 1_700_000_000)

/// Tests for EstateMaintenanceReader — the production adapter that binds
/// `MaintenanceSubstrateReader` to a live GeniusLocusKit estate.
///
/// Active-drawer, learned-reference and bounded-scan tests use fake estate reads.
/// GeniusLocusKit's UnifiedAuditLogIntegrationTests.swift covers audit-chain integrity.
@Suite("EstateMaintenanceReader — production adapter integration")
struct EstateMaintenanceReaderTests {

    // MARK: - Infrastructure

    /// A live drawer as a capture stores it: not tombstoned, adjective
    /// state raw 0 (active, Cluster A).
    private func liveDrawer(content: String) -> Drawer {
        Drawer(
            id: content,
            content: content,
            parentNodeId: "test-room-node",
            addedBy: "reader-test",
            filedAt: captureNow,
            embeddingModelID: "test-model-v1",
            tombstonedAt: nil,
            adjectiveBitmap: 0
        )
    }

    /// A reader over fake estate reads: the bounded drawer scan returns
    /// `drawers`, the learned-reference and qid-pending reads return nothing,
    /// and the audit read returns an empty log.
    private func fakeReader(drawers: [Drawer] = []) -> EstateMaintenanceReader {
        EstateMaintenanceReader(
            allDrawers: { limit in limit.map { Array(drawers.prefix($0)) } ?? drawers },
            recallLearnedReferences: { [] },
            qidPendingDrawers: { _ in [] },
            currentAuditLog: { UnifiedAuditLog() })
    }

    // MARK: - § 1  activeDrawers

    @Test("activeDrawers returns non-tombstoned Cluster-A drawers")
    func activeDrawersReturnsLiveClusterARows() async throws {
        // Two live drawers (both start active / Cluster A by default).
        let reader = fakeReader(drawers: [
            liveDrawer(content: "drawer alpha"),
            liveDrawer(content: "drawer beta"),
        ])
        let active = try await reader.activeDrawers()

        #expect(active.count == 2, "both live drawers should be in activeDrawers")
        // All returned drawers must be non-tombstoned and Cluster A.
        for drawer in active {
            #expect(drawer.tombstonedAt == nil, "active drawer must not be tombstoned")
            #expect(drawer.state.isClusterA, "active drawer must be in Cluster A")
        }
    }


    @Test("allActiveDrawers reaches beyond the bounded active scan")
    func allActiveDrawersIsUnbounded() async throws {
        let forbidden = Drawer(
            id: "last", content: "last", parentNodeId: "test-room-node", addedBy: "reader-test",
            filedAt: captureNow, embeddingModelID: "test-model-v1", tombstonedAt: nil,
            adjectiveBitmap: (48 << 6) | (32 << 12))
        let reader = fakeReader(drawers: (0..<512).map { liveDrawer(content: "row \($0)") } + [forbidden])
        let all = try await reader.allActiveDrawers()
        #expect(all.count == 513)
        #expect(all.contains { $0.id == "last" })
        #expect(try await reader.activeDrawers().count == 512)
    }

    // MARK: - § 4  Signal reads

    @Test("learnedReferences returns [] for estate with no references")
    func learnedReferencesEmptyForEstateWithNoReferences() async throws {
        // The fake's recallLearnedReferences returns [] → learnedReferences returns [].
        // The implementation reads from recallLearnedReferences; a read that
        // returns zero references yields zero observations.
        let reader = fakeReader()
        let refs = try await reader.learnedReferences()
        #expect(refs.isEmpty, "no references in estate → learnedReferences returns []")
    }



    @Test("activeDrawers/tombstonedDrawers use the bounded scan and return seeded rows")
    func boundedScanReturnsSeededRows() async throws {
        let reader = fakeReader(drawers: (0..<3).map { liveDrawer(content: "row \($0)") })
        let active = try await reader.activeDrawers()
        #expect(active.count == 3, "all three live rows are read via the bounded scan")
        let tombstoned = try await reader.tombstonedDrawers()
        #expect(tombstoned.isEmpty, "nothing tombstoned yet")
    }
}
