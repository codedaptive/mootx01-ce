import Foundation
import PersistenceKit
@testable import SubstrateLib
import SubstrateTypes
import Testing
@testable import LocusKit

extension FactSourceRegradeTests {
    @Test("the upgrade repair moves each active, pending and contested fact to the stricter of its floor and its source, once; its floor holds only the fields stricter than the source; nothing loosens; a second run is a no-op")
    func laxFactRepair() async throws {
        let f = try await fixture()
        // No correction first: every fixture fact has an unrecorded floor.
        let accepted = try await addAccepted(f, Self.acceptedID)
        let source = bits(try await row(f.storage, "drawers", f.source.id), "adjectiveBitmap")
        try await file(f, Self.secretID, adjective: with(source & ~63, sensitivity: 48))
        var before: [String: StorageRow] = [:]
        for id in Self.regraded + Self.untouched + [Self.acceptedID, Self.secretID] {
            before[id] = try await row(f.storage, "kg_facts", id)
        }
        // Raise the source behind the re-grade's back, as the upgrade repair finds it.
        let raised = with(source, sensitivity: 16, trust: 4)
        _ = try await f.storage.rowStore.update(table: "drawers", values: ["adjectiveBitmap": .bitmap(raised)],
            where: .eq(Column(table: "drawers", name: "id"), .text(f.source.id)))
        let now = Date(timeIntervalSince1970: 1_800_000_000)
        #expect(try await LaxFactRegrade.backfill(storage: f.storage, now: now).regraded == Self.regraded.count + 1)
        for id in Self.regraded {
            let fact = try await row(f.storage, "kg_facts", id)
            let prior = bits(before[id]!, "adjectiveBitmap")
            #expect(bits(fact, "adjectiveBitmap") == FactSourceRegrade.stricter(fact: prior, source: raised), "\(id): the stricter of each field")
            #expect(KGFact.accessFloor(operational: bits(fact, "operationalBitmap")) == FactSourceRegrade.laxestAccess,
                    "\(id): laxer than its source everywhere, so no field is floored")
            let regrade = try await regradeEvents(f.estate, id)
            #expect(regrade.count == 1 && regrade.first?.actor == LaxFactRegrade.actor, "\(id): one event")
        }
        let secretRow = try await row(f.storage, "kg_facts", Self.secretID)
        let secret = bits(secretRow, "adjectiveBitmap")
        #expect((secret >> 6) & 63 == 48, "a fact stricter than its source is never loosened")
        #expect((secret >> 18) & 63 == 4, "and takes the source's stricter trust")
        #expect(KGFact.accessFloor(operational: bits(secretRow, "operationalBitmap")) == with(0, sensitivity: 48, exportability: 0, trust: 0),
                "its floor is the field it holds stricter than its source")
        for id in Self.untouched + [Self.acceptedID] {
            #expect(try await row(f.storage, "kg_facts", id).values == before[id]!.values, "\(id): not this step's")
        }
        #expect(bits(before[Self.acceptedID]!, "adjectiveBitmap") == accepted)
        var counts: [String: Int] = [:]
        for id in Self.regraded + [Self.secretID] { counts[id] = try await events(f.estate, id).count }
        #expect(try await LaxFactRegrade.backfill(storage: f.storage, now: now) == LaxFactRegrade.Counts())
        for id in Self.regraded + [Self.secretID] {
            #expect(try await events(f.estate, id).count == counts[id], "\(id): the second run writes nothing")
        }
    }

    @Test("filedAt text with milliseconds reads to its exact millisecond, as the Rust parser and the HLC stamps read it")
    func filedMillisReadsTheExactMillisecond() {
        #expect(LaxFactRegrade.filedMillis(StorageRow(values: ["filedAt": .text("2026-09-21T14:13:20.002Z")])) == 1_790_000_000_002)
        #expect(LaxFactRegrade.filedMillis(StorageRow(values: ["filedAt": .int(1_790_000_000_002)])) == 1_790_000_000_002)
        #expect(LaxFactRegrade.filedMillis(StorageRow(values: [:])) == nil)
    }

    @Test("the trail-cleared note names each floor field the filing reading cleared, in field order")
    func trailClearedNoteNamesClearedFieldsInOrder() {
        // Today's reading floors restricted sensitivity, private exportability
        // and derived trust; the filing reading floors the trust alone.
        let today = with(FactSourceRegrade.laxestAccess, sensitivity: 32, exportability: 0, trust: 4)
        let filing = with(FactSourceRegrade.laxestAccess, trust: 4)
        #expect(FactSourceRegrade.trailClearedFields(today: today, filing: filing) == ["sensitivity", "exportability"])
        #expect(FactSourceRegrade.trailClearedNote(FactSourceRegrade.trailClearedFields(today: today, filing: filing))
                == "; floor fields cleared by the source's audit trail at filing: sensitivity, exportability")
        #expect(FactSourceRegrade.trailClearedNotePrefix == "; floor fields cleared by the source's audit trail at filing: ")
        // A field the filing reading floors and today's does not is added, not cleared.
        #expect(FactSourceRegrade.trailClearedFields(today: filing, filing: today).isEmpty)
        #expect(FactSourceRegrade.trailClearedFields(today: today, filing: today).isEmpty)
        #expect(FactSourceRegrade.trailClearedFields(today: FactSourceRegrade.laxestAccess,
                                                     filing: FactSourceRegrade.laxestAccess).isEmpty)
    }
}
