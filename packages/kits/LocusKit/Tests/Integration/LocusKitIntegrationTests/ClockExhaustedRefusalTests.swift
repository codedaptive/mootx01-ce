import Foundation
import PersistenceKit
import SubstrateTypes
import Testing
@testable import LocusKit

@Suite(.scratchDirectory)
struct ClockExhaustedRefusalTests {
    @Test(arguments: ["capture", "addTunnelAudited", "drawAuditStamp", "createRoot"])
    func exhaustedClockRefusesWithoutWriting(verb: String) async throws {
        let storage = try TestStorage.sqliteThrowing(TestStorage.tempURL())
        let exhausted = HLCGenerator(nodeID: 1, lastPhysical: .max, lastLogical: .max)
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let store = try await DrawerStore(storage: storage, hlc: exhausted, now: now)
        let nodes = NodeStore(storage: storage, hlc: exhausted)
        let drawerCount = try await store.allDrawers().count
        let tunnelCount = try await store.allTunnels().count
        let nodeCount = try await storage.rowStore.query(
            table: "nodes", where: .isTrue, orderBy: [], limit: nil, offset: nil).count
        let auditCount = try await storage.auditLog.count()

        await #expect(throws: LocusKitError.hlcCounterExhausted) {
            switch verb {
            case "capture":
                try await store.addDrawer(Drawer(
                    id: UUID().uuidString, content: "capture", parentNodeId: "test-parent",
                    addedBy: "test-agent", filedAt: now, embeddingModelID: "test-model"), now: now)
            case "addTunnelAudited":
                _ = try await store.addTunnelAudited(Tunnel(
                    id: UUID().uuidString, sourceWing: "w", sourceRoom: "r",
                    targetWing: "w", targetRoom: "r", label: "link",
                    addedBy: "test-agent", filedAt: now), changedBy: "test-agent", now: now)
            case "drawAuditStamp":
                _ = try await store.drawAuditStamp(nowMillis: 1_700_000_000_000)
            case "createRoot":
                _ = try await nodes.createRoot(displayName: "Estate", now: now)
            default:
                Issue.record("Unexpected test verb: \(verb)")
            }
        }

        #expect(try await store.allDrawers().count == drawerCount)
        #expect(try await store.allTunnels().count == tunnelCount)
        #expect(try await storage.rowStore.query(
            table: "nodes", where: .isTrue, orderBy: [], limit: nil, offset: nil).count == nodeCount)
        #expect(try await storage.auditLog.count() == auditCount)
    }

    @Test func siblingExpungeRollsBackOnClockExhaustion() async throws {
        let storage = try TestStorage.sqliteThrowing(TestStorage.tempURL())
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let healthy = try await DrawerStore(storage: storage, hlc: HLCGenerator(nodeID: 1), now: now)
        let lineage = UUID()
        let ids = [UUID().uuidString, UUID().uuidString]
        for id in ids {
            try await healthy.addDrawer(Drawer(
                id: id, content: "capture \(id)", parentNodeId: "test-parent",
                addedBy: "test-agent", filedAt: now, embeddingModelID: "test-model",
                lineageID: lineage, udcCode: "001"), now: now)
        }
        let store = try await DrawerStore(storage: storage,
            hlc: HLCGenerator(nodeID: 1, lastPhysical: .max, lastLogical: .max - 1), now: now)
        let order = [OrderClause(column: Column(table: "drawers", name: "id"), direction: .ascending)]
        let before = try await storage.rowStore.query(
            table: "drawers", where: .isTrue, orderBy: order, limit: nil, offset: nil)
        try #require(before.count == 2)
        let auditCount = try await storage.auditLog.count()

        await #expect(throws: LocusKitError.hlcCounterExhausted) {
            try await store.expungeGated(drawerId: ids[1], changedBy: "test-agent", now: now)
        }

        let after = try await storage.rowStore.query(
            table: "drawers", where: .isTrue, orderBy: order, limit: nil, offset: nil)
        #expect(after.map(\.values) == before.map(\.values))
        #expect(try await storage.auditLog.count() == auditCount)
    }

    @Test func regradeRefusesWhenReservationExhaustsClock() async throws {
        let storage = try TestStorage.sqliteThrowing(TestStorage.tempURL())
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let healthy = try await DrawerStore(storage: storage, hlc: HLCGenerator(nodeID: 1), now: now)
        let id = UUID().uuidString
        try await healthy.addDrawer(Drawer(
            id: id, content: "capture", parentNodeId: "test-parent", addedBy: "test-agent",
            filedAt: now, embeddingModelID: "test-model", udcCode: "001"), now: now)
        try await healthy.addKGFact(KGFact(id: UUID().uuidString, subject: "s", predicate: "p",
            object: "o", sourceDrawerID: id, filedAt: now))
        let store = try await DrawerStore(storage: storage,
            hlc: HLCGenerator(nodeID: 1, lastPhysical: .max, lastLogical: .max - 1), now: now)
        let drawers = try await storage.rowStore.query(
            table: "drawers", where: .isTrue, orderBy: [], limit: nil, offset: nil)
        let facts = try await storage.rowStore.query(
            table: "kg_facts", where: .isTrue, orderBy: [], limit: nil, offset: nil)
        try #require(drawers.count == 1 && facts.count == 1)
        let auditCount = try await storage.auditLog.count()

        await #expect(throws: LocusKitError.hlcCounterExhausted) {
            try await store.mutateAdjective(drawerId: id, newAdjective: 2048,
                changedBy: "test-agent", now: now)
        }

        let afterDrawers = try await storage.rowStore.query(
            table: "drawers", where: .isTrue, orderBy: [], limit: nil, offset: nil)
        let afterFacts = try await storage.rowStore.query(
            table: "kg_facts", where: .isTrue, orderBy: [], limit: nil, offset: nil)
        #expect(afterDrawers.map(\.values) == drawers.map(\.values))
        #expect(afterFacts.map(\.values) == facts.map(\.values))
        #expect(try await storage.auditLog.count() == auditCount)
    }

    @Test func expungeRefusesExhaustedClockWithoutWriting() async throws {
        let storage = try TestStorage.sqliteThrowing(TestStorage.tempURL())
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let healthy = try await DrawerStore(storage: storage, hlc: HLCGenerator(nodeID: 1), now: now)
        let id = UUID().uuidString
        try await healthy.addDrawer(Drawer(
            id: id, content: "capture", parentNodeId: "test-parent",
            addedBy: "test-agent", filedAt: now, embeddingModelID: "test-model"), now: now)
        let exhausted = try await DrawerStore(
            storage: storage, hlc: HLCGenerator(nodeID: 1, lastPhysical: .max, lastLogical: .max),
            now: now)
        let before = try await storage.rowStore.query(
            table: "drawers", where: .isTrue, orderBy: [], limit: nil, offset: nil)
        try #require(before.count == 1)
        let auditCount = try await storage.auditLog.count()
        #expect(auditCount == 1)

        await #expect(throws: LocusKitError.hlcCounterExhausted) {
            try await exhausted.expungeGated(drawerId: id, changedBy: "test-agent", now: now)
        }

        let after = try await storage.rowStore.query(
            table: "drawers", where: .isTrue, orderBy: [], limit: nil, offset: nil)
        try #require(after.count == 1)
        #expect(after[0].values == before[0].values)
        #expect(try await storage.auditLog.count() == auditCount)
    }
}
