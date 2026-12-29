import Foundation
import Testing
import PersistenceKit
@testable import LocusKit

@Suite("AtomicConflictProposalTests", .scratchDirectory)
struct AtomicConflictProposalTests {
    private func makeFixture() async throws -> (DrawerStore, any Storage, URL, Drawer, Drawer) {
        let url = TestStorage.tempURL()
        let storage = TestStorage.sqlite(url)
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let store = try await DrawerStore(storage: storage, now: now)
        let nodes = NodeStore(storage: storage)
        let root = try await nodes.createRoot(displayName: "Estate", now: now)
        let wing = try await nodes.createNode(displayName: "Wing", parentId: root.id, now: now)
        let room = try await nodes.createNode(displayName: "Room", parentId: wing.id, now: now)
        let source = Drawer(
            id: TestStorage.tid("atomic-source"), content: "source evidence",
            parentNodeId: room.id.uuidString, addedBy: "test", filedAt: now,
            embeddingModelID: "test-model")
        let target = Drawer(
            id: TestStorage.tid("atomic-target"), content: "target evidence",
            parentNodeId: room.id.uuidString, addedBy: "test", filedAt: now,
            embeddingModelID: "test-model")
        try await store.addDrawer(source, now: now)
        try await store.addDrawer(target, now: now)
        return (store, storage, url, source, target)
    }

    private func request(source: Drawer, target: Drawer) throws -> AtomicConflictProposalRequest {
        try S241Fixture.request(source: source, target: target)
    }

    private static let filedAt = Date(timeIntervalSince1970: 1_700_000_001)

    @Test("atomic conflict proposal creates once, replays the stored tunnel, and rejects stale evidence")
    func createReplayAndStaleRevalidation() async throws {
        let (store, _, url, source, target) = try await makeFixture()
        let valid = try request(source: source, target: target)

        let created = try await store.fileAtomicConflictProposal(valid, now: Self.filedAt)
        let createdTunnel = try #require(created.tunnel)
        #expect(createdTunnel.lifecycle == .proposed)

        let replayed = try await store.fileAtomicConflictProposal(valid, now: Self.filedAt)
        let replayedTunnel = try #require(replayed.tunnel)
        #expect(replayedTunnel.id == createdTunnel.id)
        #expect(replayedTunnel.lifecycle == .proposed)
        #expect(try await store.allTunnels().filter { $0.kind == .contradicts }.count == 1)

        let stale = S241Fixture.with(valid, sourceDigest: String(repeating: "0", count: 64))
        if case .stale = try await store.fileAtomicConflictProposal(stale, now: Self.filedAt) {
            // Expected: validation and write share one serializable transaction.
        } else {
            Issue.record("stale evidence must not create or replay a proposal")
        }
        #expect(try await store.allTunnels().filter { $0.kind == .contradicts }.count == 1)
    }

    @Test("evidence filed in a chest resolves its endpoints to the room (ADR-026)")
    func endpointsResolveThroughChests() async throws {
        let (store, storage, url, source, target) = try await makeFixture()
        let nodes = NodeStore(storage: storage)
        let roomId = UUID(uuidString: source.parentNodeId)!
        let now = Date(timeIntervalSince1970: 1_700_000_002)
        let chest = try await nodes.createChest(roomId: roomId, name: String(repeating: "0", count: 128), now: now)
        let inChestSource = Drawer(
            id: TestStorage.tid("chest-source"), content: "the service is enabled",
            parentNodeId: chest.id.uuidString, addedBy: "test", filedAt: now, embeddingModelID: "test-model")
        let inChestTarget = Drawer(
            id: TestStorage.tid("chest-target"), content: "the service is not enabled",
            parentNodeId: chest.id.uuidString, addedBy: "test", filedAt: now, embeddingModelID: "test-model")
        try await store.addDrawer(inChestSource, now: now)
        try await store.addDrawer(inChestTarget, now: now)
        _ = target
        let created = try await store.fileAtomicConflictProposal(
            try request(source: inChestSource, target: inChestTarget), now: Self.filedAt)
        let tunnel = try #require(created.tunnel)
        #expect(tunnel.sourceRoom == "Room" && tunnel.targetRoom == "Room")
        #expect(tunnel.sourceWing == "Wing" && tunnel.targetWing == "Wing")
    }

    @Test("selected evidence tombstoned after analysis cannot file a contradiction")
    func tombstonedSelectedEvidenceDoesNotWrite() async throws {
        let (store, storage, url, source, target) = try await makeFixture()
        let selected = try request(source: source, target: target)

        _ = try await storage.rowStore.update(
            table: "drawers",
            values: ["tombstonedAt": .timestamp(Date(timeIntervalSince1970: 1_700_000_002))],
            where: .eq(Column(table: "drawers", name: "id"), .text(source.id))
        )

        if case .stale = try await store.fileAtomicConflictProposal(selected, now: Self.filedAt) {
            // Expected: selection no longer identifies live evidence.
        } else {
            Issue.record("tombstoned selected evidence must not file a contradiction")
        }
        #expect(try await store.allTunnels().filter { $0.kind == .contradicts }.isEmpty)
    }

    @Test("selected evidence withdrawn after analysis cannot file a contradiction")
    func withdrawnSelectedEvidenceDoesNotWrite() async throws {
        let (store, _, url, source, target) = try await makeFixture()
        let selected = try request(source: source, target: target)

        try await store.mutateState(
            drawerId: source.id,
            to: .withdrawn,
            via: .retract,
            changedBy: "test",
            now: TestInstant.now
        )

        if case .stale = try await store.fileAtomicConflictProposal(selected, now: Self.filedAt) {
            // Expected: selection no longer identifies currently believed evidence.
        } else {
            Issue.record("withdrawn selected evidence must not file a contradiction")
        }
        #expect(try await store.allTunnels().filter { $0.kind == .contradicts }.isEmpty)
    }

    @Test("superseded replay reports settled without filing a replacement")
    func supersededReplayIsSettled() async throws {
        let (store, _, url, source, target) = try await makeFixture()
        let selected = try request(source: source, target: target)
        let superseded = Tunnel(
            id: UUID().uuidString,
            sourceWing: "Wing", sourceRoom: "Room", sourceDrawerId: source.id,
            targetWing: "Wing", targetRoom: "Room", targetDrawerId: target.id,
            label: S241Fixture.stored(selected.label, replay: selected.replayIdentity), kind: .contradicts,
            operationalBitmap: Int64(TunnelLifecycle.superseded.rawValue << 3),
            addedBy: "test", filedAt: Self.filedAt
        )
        try await store.addTunnel(superseded)

        if case .settled = try await store.fileAtomicConflictProposal(selected, now: Self.filedAt) {
            // Expected: the selected replay identity already reached a terminal lifecycle.
        } else {
            Issue.record("superseded replay must report settled")
        }
        #expect(try await store.allTunnels().filter { $0.kind == .contradicts }.count == 1)
    }
}

private extension AtomicConflictProposalOutcome {
    var tunnel: Tunnel? {
        switch self {
        case .created(let tunnel), .existing(let tunnel): tunnel
        case .settled, .stale: nil
        }
    }
}
