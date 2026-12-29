import Foundation
import PersistenceKit
@testable import SubstrateLib
import SubstrateTypes
import Testing
@testable import LocusKit

extension FactSourceRegradeTests {
    @Test("a run with marks beside a held source: each mark is counted as regraded with the held fact's re-derivation, which keeps its reason and the source's anchor; the run's events have their own HLCs; a second run writes nothing")
    func laxFactRepairCountsMarksBesideAHeldSource() async throws {
        let f = try await fixture()
        let source = try await row(f.storage, "drawers", f.source.id)
        let emptySource = "00000000-0000-4000-8000-00000000f1d0"
        let absentSource = "00000000-0000-4000-8000-00000000f1d1"
        let held = "00000000-0000-4000-8000-00000000f1d2"
        let markableFloor = wholeFloor(with(0, sensitivity: 16), keeping: reviewBits)
        try await plantStoredFact(f, emptySource, sourceID: "", adjective: with(0, sensitivity: 16, trust: 2),
                                  operational: markableFloor)
        try await plantStoredFact(f, absentSource, sourceID: Self.absentDrawer,
                                  adjective: with(Int64(RowState.pending.rawValue), sensitivity: 16, trust: 2),
                                  operational: markableFloor)
        // Filed elevated under the source's own access, with a whole floor: the
        // shape the upgrade repair re-derives per field.
        let filed = with(bits(source, "adjectiveBitmap") & ~63, sensitivity: 16)
        try await plantStoredFact(f, held, sourceID: f.source.id, adjective: filed,
                                  operational: wholeFloor(filed, keeping: reviewBits))
        let ids = [emptySource, absentSource, held]
        var before: [String: StorageRow] = [:]
        for id in ids { before[id] = try await row(f.storage, "kg_facts", id) }
        let now = Date(timeIntervalSince1970: 1_800_000_000)
        let auditBefore = try await f.storage.auditLog.count()
        #expect(try await LaxFactRegrade.backfill(storage: f.storage, now: now) == LaxFactRegrade.Counts(regraded: 3),
                "the two marks and the held fact's re-derivation, each written once; none fell back on the trail or cleared a field")
        try await expectMarked(f, emptySource, reason: Self.markReason(""), before: before[emptySource]!)
        try await expectMarked(f, absentSource, reason: Self.markReason(Self.absentDrawer), before: before[absentSource]!)
        // Held: re-derived per field against its source. A mark is written only for a fact with no source.
        let heldOperational = bits(try await row(f.storage, "kg_facts", held), "operationalBitmap")
        #expect(KGFact.accessFloor(operational: heldOperational) == with(0, sensitivity: 16, exportability: 32, trust: 0),
                "re-derived per field: only the elevated sensitivity stays floored")
        #expect(heldOperational & KGFact.accessFloorPerFieldMask != 0, "the held floor is marked per field")
        #expect(heldOperational & reviewBits == reviewBits, "the review bits are kept")
        let heldEvents = try await regradeEvents(f.estate, held)
        #expect(heldEvents.count == 1, "one re-grade event for the held fact")
        #expect(heldEvents.first?.reason == FactSourceRegrade.floorRecordedReason(f.source.id),
                "the held fact keeps the re-derivation reason, with no mark reason")
        #expect(heldEvents.first?.afterLatticeAnchor == sourceAnchor(source), "and the source's anchor")
        var stamps: [HLC] = []
        for id in ids { stamps += try await events(f.estate, id).map(\.hlc) }
        #expect(Set(stamps).count == stamps.count, "every event of the run has its own HLC")
        #expect(try await f.storage.auditLog.count() == auditBefore + 3, "one event per written fact")
        var after: [String: StorageRow] = [:]
        for id in ids { after[id] = try await row(f.storage, "kg_facts", id) }
        #expect(try await LaxFactRegrade.backfill(storage: f.storage, now: now) == LaxFactRegrade.Counts(),
                "a second run writes nothing and counts nothing")
        for id in ids {
            #expect(try await row(f.storage, "kg_facts", id).values == after[id]!.values, "\(id): unchanged by the second run")
        }
    }

    @Test("a live source correction does not mark a source-less fact's stored whole floor", arguments: ["empty", "absent"])
    func liveCorrectionDoesNotMarkASourceLessFloor(_ kind: String) async throws {
        let f = try await fixture()
        let id = "00000000-0000-4000-8000-00000000f1f0"
        try await plantStoredFact(f, id, sourceID: kind == "empty" ? "" : Self.absentDrawer,
                                  adjective: with(0, sensitivity: 16, trust: 2),
                                  operational: wholeFloor(with(0, sensitivity: 16), keeping: reviewBits))
        let before = try await row(f.storage, "kg_facts", id)
        try await f.estate.mutate(rowID: f.source.id, kind: .correctSensitivity(.restricted), now: filedAt)
        #expect(try await row(f.storage, "kg_facts", id).values == before.values,
                "only the upgrade entry may mark a source-less floor")
        #expect(try await events(f.estate, id).isEmpty, "no live event for the source-less fact")
    }

    @Test("a mark the gate refuses rolls back the marks written before it in the same run: a fact with no source whose adjective is I-22 is refused with the re-grade's prefix, the earlier mark's row and audit event are not kept, and the refused row keeps its stored floor")
    func laxFactRepairRefusalRollsBackAnEarlierMark() async throws {
        let f = try await fixture()
        // Facts run in ID order, so `earlier` is marked before `refused` is reached.
        let earlier = "00000000-0000-4000-8000-00000000f1e0"
        let refused = "00000000-0000-4000-8000-00000000f1e1"
        try await plantStoredFact(f, earlier, sourceID: "", adjective: with(0, sensitivity: 16, trust: 2),
                                  operational: wholeFloor(with(0, sensitivity: 16, exportability: 0, trust: 0), keeping: reviewBits))
        // An arbitrary stored floor, as the repair must keep it.
        let arbitraryFloor = wholeFloor(with(0, sensitivity: 5, exportability: 1, trust: 63), keeping: reviewBits)
        try await plantStoredFact(f, refused, sourceID: Self.absentDrawer, adjective: with(0, sensitivity: 16),
                                  operational: arbitraryFloor)
        // The I-22 pair: secret sensitivity with public exportability. The insert
        // refuses it (`FactSourceRegrade.unfileableAccess`), so it is set after.
        _ = try await f.storage.rowStore.update(table: "kg_facts",
            values: ["adjectiveBitmap": .bitmap(with(0, sensitivity: 48, exportability: 32))],
            where: .eq(Column(table: "kg_facts", name: "id"), .text(refused)))
        let earlierBefore = try await row(f.storage, "kg_facts", earlier)
        let refusedBefore = try await row(f.storage, "kg_facts", refused)
        let auditBefore = try await f.storage.auditLog.count()
        do {
            _ = try await LaxFactRegrade.backfill(storage: f.storage, now: Date(timeIntervalSince1970: 1_800_000_000))
            Issue.record("expected the gate to refuse the I-22 adjective")
        } catch LocusKitError.invalidContent(let detail) {
            #expect(detail.hasPrefix("fact re-grade rejected for \(refused):"), "the refusal names the fact: \(detail)")
            #expect(!detail.contains(String(with(0, sensitivity: 48, exportability: 32))), "the refusal names no value: \(detail)")
        }
        #expect(try await row(f.storage, "kg_facts", earlier).values == earlierBefore.values,
                "the earlier mark's row is rolled back with the transaction")
        #expect(try await events(f.estate, earlier).isEmpty, "the earlier mark's event is rolled back too")
        #expect(try await row(f.storage, "kg_facts", refused).values == refusedBefore.values,
                "the refused row keeps its stored floor")
        #expect(try await events(f.estate, refused).isEmpty, "no event for the refused fact")
        #expect(try await f.storage.auditLog.count() == auditBefore, "the run keeps no audit event")
    }
}
