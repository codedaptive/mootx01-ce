import Foundation
import PersistenceKit
@testable import SubstrateLib
import SubstrateTypes
import Testing
@testable import LocusKit

extension FactSourceRegradeTests {
    /// The reason a mark's event records for a fact whose source is `sourceID`
    /// (empty, or an ID no drawer holds). An empty ID prints as nothing.
    static func markReason(_ sourceID: String) -> String {
        "stored whole access floor marked per field without a source (sourceDrawerID: \(sourceID))"
    }

    /// The stored operational bits of a whole floor holding `access`'s access
    /// fields: bit 17 set, bit 36 clear, bits 18-35 planted without the live
    /// writer's I-22 normalization, with the bits of `keeping` kept.
    func wholeFloor(_ access: Int64, keeping other: Int64 = 0) -> Int64 {
        (other & ~KGFact.accessFloorMask) | KGFact.accessFloorRecordedMask
            | ((access & FactSourceRegrade.accessMask) << KGFact.accessFloorShift)
    }

    /// Files a fact naming `sourceID` (empty, or an ID no drawer holds), then
    /// sets its stored operational bits to `operational`. The insert masks bits
    /// 17-36 (`DrawerStore.kgFactValues`), so a stored floor is set after it.
    func plantStoredFact(_ f: Fixture, _ id: String, sourceID: String, adjective: Int64,
                         operational: Int64) async throws {
        try await f.estate.store.addKGFact(KGFact(id: id, subject: "s", predicate: "p", object: id,
            sourceDrawerID: sourceID, adjectiveBitmap: adjective, filedAt: filedAt))
        _ = try await f.storage.rowStore.update(table: "kg_facts", values: ["operationalBitmap": .bitmap(operational)],
            where: .eq(Column(table: "kg_facts", name: "id"), .text(id)))
    }

    /// The row's columns but its operational bitmap, the one column a mark changes.
    private func withoutOperational(_ row: StorageRow) -> [String: TypedValue] {
        row.values.filter { $0.key != "operationalBitmap" }
    }

    /// Checks what a mark wrote for `id`, from its `before` row: the operational
    /// bitmap gained bit 36 and no other column moved; the fact's one event is
    /// the gate-admitted `regradeFromSource` record of that change, by the
    /// repair's actor, with the source-less anchor and `reason`.
    func expectMarked(_ f: Fixture, _ id: String, reason: String, before: StorageRow) async throws {
        let after = try await row(f.storage, "kg_facts", id)
        let operational = bits(before, "operationalBitmap")
        let adjective = bits(before, "adjectiveBitmap")
        let provenance = bits(before, "provenanceBitmap")
        let marked = operational | KGFact.accessFloorPerFieldMask
        #expect(bits(after, "operationalBitmap") == marked, "\(id): bit 36 is the only bit the mark writes")
        #expect(withoutOperational(after) == withoutOperational(before), "\(id): every other column is byte-equal")
        let trail = try await events(f.estate, id)
        #expect(trail.count == 1, "\(id): one audit event, the mark's")
        guard let event = trail.first else { return }
        let estate = try await FactSourceRegrade.estateIdentity(rows: f.storage.rowStore)
        let noSource = SubstrateTypes.LatticeAnchor.udcQid("", qid: "")
        #expect(event.verb == FactSourceRegrade.verb, "\(id): the regradeFromSource verb")
        #expect(event.actor == LaxFactRegrade.actor, "\(id): the repair's actor")
        #expect(event.rowId == RowKeyDerivation.deterministicRowKey(from: id), "\(id): the fact's row")
        #expect(event.estateUuid == estate.uuid, "\(id): the estate's uuid")
        #expect(event.beforeBitmaps?.adjective == adjective, "\(id): the adjective before, as stored")
        #expect(event.beforeBitmaps?.operational == operational, "\(id): the operational bitmap before, as stored")
        #expect(event.beforeBitmaps?.provenance == provenance, "\(id): the provenance before, as stored")
        #expect(event.afterBitmaps.adjective == adjective, "\(id): the adjective after, unchanged")
        #expect(event.afterBitmaps.operational == marked, "\(id): the operational bitmap after, bit 36 set")
        #expect(event.afterBitmaps.provenance == provenance, "\(id): the provenance after, unchanged")
        #expect(event.beforeLatticeAnchor == noSource && event.afterLatticeAnchor == noSource,
                "\(id): no source, so the empty anchor on both sides")
        #expect(event.reason == reason, "\(id): the reason, as written")
        #expect(event.eventID == AuditGate.contentID(estateUuid: event.estateUuid, rowId: event.rowId, hlc: event.hlc,
            verb: FactSourceRegrade.verb, after: event.afterBitmaps, afterAnchor: noSource),
            "\(id): the gate's content ID")
    }
}
