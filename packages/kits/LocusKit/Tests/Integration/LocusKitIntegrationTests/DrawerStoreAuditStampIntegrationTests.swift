import Foundation
import SubstrateTypes
import Testing
@testable import LocusKit

@Suite(.scratchDirectory)
struct DrawerStoreAuditStampIntegrationTests {
    private let nowMillis: Int64 = 4_000_000_000_000
    private let now = Date(timeIntervalSince1970: 4_000_000_000)

    private func makeStore() async throws -> DrawerStore {
        try await DrawerStore(
            storage: TestStorage.sqliteThrowing(TestStorage.tempURL()),
            hlc: HLCGenerator(nodeID: 73),
            now: now
        )
    }

    private func captureStamp(in store: DrawerStore) async throws -> HLC {
        let id = UUID()
        let drawer = Drawer(
            id: id.uuidString, content: "audit stamp capture", parentNodeId: "test-parent",
            addedBy: "test-agent", filedAt: now, embeddingModelID: "test-model"
        )
        try await store.addDrawer(drawer, now: now)
        let events = try await store.auditEventsForRow(id)
        try #require(events.count == 1)
        let event = try #require(events.first)
        #expect(event.verb == "capture")
        return event.hlc
    }

    @Test func drawsFollowStoreWriteAtSameMillisecond() async throws {
        let store = try await makeStore()
        let written = try await captureStamp(in: store)
        let a = try await store.drawAuditStamp(nowMillis: nowMillis)
        let b = try await store.drawAuditStamp(nowMillis: nowMillis)

        #expect(written == HLC(physicalTime: nowMillis, logicalCount: 0, nodeID: 73))
        #expect(a == HLC(physicalTime: nowMillis, logicalCount: 1, nodeID: 73))
        #expect(b == HLC(physicalTime: nowMillis, logicalCount: 2, nodeID: 73))
        #expect(written < a)
        #expect(a < b)
    }

    @Test func storeWriteFollowsDrawsAtSameMillisecond() async throws {
        let store = try await makeStore()
        let a = try await store.drawAuditStamp(nowMillis: nowMillis)
        let b = try await store.drawAuditStamp(nowMillis: nowMillis)
        let written = try await captureStamp(in: store)

        #expect(a == HLC(physicalTime: nowMillis, logicalCount: 0, nodeID: 73))
        #expect(b == HLC(physicalTime: nowMillis, logicalCount: 1, nodeID: 73))
        #expect(written == HLC(physicalTime: nowMillis, logicalCount: 2, nodeID: 73))
        #expect(a < b)
        #expect(b < written)
    }

    @Test func drawnStampUsesStoreNodeID() async throws {
        let store = try await makeStore()
        let written = try await captureStamp(in: store)
        let drawn = try await store.drawAuditStamp(nowMillis: nowMillis)

        #expect(written.nodeID == 73)
        #expect(drawn.nodeID == 73)
        #expect(drawn.nodeID == written.nodeID)
    }
}
