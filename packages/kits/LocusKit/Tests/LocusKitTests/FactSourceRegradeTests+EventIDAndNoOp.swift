import Foundation
import PersistenceKit
@testable import SubstrateLib
import SubstrateTypes
import Testing
@testable import LocusKit

extension FactSourceRegradeTests {
    @Test("a re-grade event's ID matches the shared Swift/Rust content-ID vector and the gate's content ID on fixed end-to-end writer inputs")
    func regradeEventIdMatchesTheCrossPortVector() async throws {
        // Both ports pin these exact wire fields, independently of the writer fixture.
        let sharedEstate = UUID(uuidString: "6f1c1a2e-3b4d-4e5f-8a9b-0c1d2e3f4a5b")!
        let sharedRow = RowKeyDerivation.deterministicRowKey(from: Self.active)
        let sharedHLC = HLC(physicalTime: 1_790_000_000_000, logicalCount: 1, nodeID: 7)
        let sharedAnchor = SubstrateTypes.LatticeAnchor(udcCode: 0x0102030405060708,
                                                       qidPointer: 0x1112131415161718)
        let sharedID = UUID(uuidString: "d1493ef6-2723-cf87-fca6-b5931ea7b9de")!
        #expect(AuditGate.contentID(estateUuid: sharedEstate, rowId: sharedRow, hlc: sharedHLC,
            verb: FactSourceRegrade.verb, after: (2048, 0, 7), afterAnchor: sharedAnchor) == sharedID)

        let f = try await fixture()
        let estate = UUID(uuidString: "00000000-0000-4000-8000-000000000001")!
        // `now` 2026-10-24T00:00:00Z in epoch milliseconds, logical count 0, node 1.
        let hlc = HLC(physicalTime: 1_792_800_000_000, logicalCount: 0, nodeID: 1)
        let anchor = SubstrateTypes.LatticeAnchor.udcQid("004", qid: "")
        // The fact is filed with no floor (operational 0): the insert masks bits
        // 17-36 (`DrawerStore.kgFactValues`), so a floor cannot be planted. No
        // field of the fact is stricter than its restricted source, so the write
        // records the laxest floor: bit 17 (recorded), bit 29 (the floor's
        // exportability raw 32, public, so no field is floored) and bit 36 (per field).
        let recordedFloor: Int64 = (1 << 17) | (1 << 29) | (1 << 36)
        // Computed from the content-ID formula (`AuditGate.contentID`, Rust
        // `audit_gate::content_id`) on the inputs above, with the after triple
        // (adjective raw 2048 = restricted, operational `recordedFloor`, provenance 0).
        // The Rust twin (`regrade_event_id_matches_the_cross_port_vector`) runs its
        // writer on the same inputs and pins the same stored bitmaps and ID.
        let pinned = UUID(uuidString: "a84ae752-b99b-f7d9-a1b0-58dc597a829a")!
        #expect(AuditGate.contentID(estateUuid: estate, rowId: RowKeyDerivation.deterministicRowKey(from: "fact-r279"),
            hlc: hlc, verb: FactSourceRegrade.verb, after: (2048, recordedFloor, 0), afterAnchor: anchor) == pinned)

        // The writer, on the same inputs: the source's access raised to restricted, one re-grade of the fact.
        let source = try await f.estate.capture(CaptureFrame(content: "Vector source.", channel: .typed, room: "regrade",
            latticeAnchor: LatticeAnchor(udcCode: "004"), addedBy: "test-agent", embeddingModelID: "minilm-v6"), now: filedAt)
        try await f.estate.store.addKGFact(KGFact(id: "fact-r279", subject: "s", predicate: "p", object: "o",
            sourceDrawerID: source.id, adjectiveBitmap: 0, filedAt: filedAt))
        let outcome = try await f.storage.transaction(isolation: .serializable) { txn in
            _ = try await txn.rowStore.update(table: "drawers", values: ["adjectiveBitmap": .bitmap(2048)],
                where: .eq(Column(table: "drawers", name: "id"), .text(source.id)))
            return try await FactSourceRegrade.apply(sourceID: source.id, priorSource: nil, rows: txn.rowStore,
                auditLog: txn.auditLog, estateUuid: estate, actor: "test", stamp: { hlc })
        }
        #expect(outcome == FactSourceRegrade.Outcome(regraded: 1, demoted: 0, heldUp: 0))
        let stored = try await row(f.storage, "kg_facts", "fact-r279")
        #expect(bits(stored, "adjectiveBitmap") == 2048)
        #expect(bits(stored, "operationalBitmap") == recordedFloor)
        let reEvents = try await regradeEvents(f.estate, "fact-r279")
        #expect(reEvents.count == 1, "one re-grade event for the fact")
        guard let event = reEvents.first else { return }
        #expect(event.estateUuid == estate && event.hlc == hlc)
        #expect(event.rowId == RowKeyDerivation.deterministicRowKey(from: "fact-r279"))
        #expect(event.beforeBitmaps?.adjective == 0 && event.beforeBitmaps?.operational == 0
                && event.beforeBitmaps?.provenance == 0)
        #expect(event.afterBitmaps == (2048, recordedFloor, 0))
        #expect(event.beforeLatticeAnchor == anchor && event.afterLatticeAnchor == anchor)
        #expect(event.eventID == pinned, "the gate-issued ID is the vector's")
    }

    @Test("a second identical re-grade is a no-op: no write and no event")
    func identicalRegradeIsANoOp() async throws {
        let f = try await fixture()
        try await f.estate.mutate(rowID: f.source.id, kind: .correctSensitivity(.elevated), now: filedAt)
        try await f.estate.mutate(rowID: f.source.id, kind: .correctTrust(.observed), now: filedAt)
        let sourceEvents = try await events(f.estate, f.source.id).count
        var facts: [String: StorageRow] = [:]
        var factEvents: [String: Int] = [:]
        for id in Self.regraded {
            facts[id] = try await row(f.storage, "kg_facts", id)
            factEvents[id] = try await events(f.estate, id).count
        }
        let drawer = try await row(f.storage, "drawers", f.source.id)

        try await f.estate.mutate(rowID: f.source.id, kind: .correctSensitivity(.elevated), now: filedAt)
        try await f.estate.mutate(rowID: f.source.id, kind: .correctTrust(.observed), now: filedAt)

        #expect(try await events(f.estate, f.source.id).count == sourceEvents, "no drawer event")
        #expect(try await row(f.storage, "drawers", f.source.id).values == drawer.values, "no drawer write")
        for id in Self.regraded {
            #expect(try await events(f.estate, id).count == factEvents[id], "\(id): no fact event")
            #expect(try await row(f.storage, "kg_facts", id).values == facts[id]!.values, "\(id): no fact write")
        }
    }
}
