import Foundation
import PersistenceKit
@testable import SubstrateLib
import SubstrateTypes
import Testing
@testable import LocusKit

extension FactSourceRegradeTests {
    @Test("the upgrade repair reads each floor against its source at filing time: a source relaxed after filing leaves no floor and the fact follows it both ways, a field filed stricter is kept though the source has met it, a fact filed before the capture's stamp reads the capture, a change in the filing's millisecond counts as before it, a trail that does not replay to its row falls back to the source today and is counted and noted; a second run is a no-op")
    func laxFactRepairReadsTheSourceAtFiling() async throws {
        let f = try await fixture()
        try await f.estate.mutate(rowID: f.source.id, kind: .correctTrust(.canonical), now: filedAt)
        // Filed after the canonical correction, the source changed after that.
        let filed = try await trailEnd(f).addingTimeInterval(1)
        let source = bits(try await row(f.storage, "drawers", f.source.id), "adjectiveBitmap")
        #expect(!FactSourceRegrade.isPublic(source) && (source >> 18) & 63 == 3, "private and canonical")
        let trail = try await events(f.estate, f.source.id)
        let captured = try #require(trail.first).afterBitmaps.adjective
        #expect(trail.first?.beforeBitmaps == nil && trail.first!.hlc.physicalTime > EpochMillis.from(filedAt),
                "the capture event comes first, stamped after the fixture's filing time")
        // Relaxed: filed at its source's access. Strict: filed derived (trust
        // 4), stricter than the canonical source. Early: filed at the captured
        // access at the fixture's filing time, before the capture event's
        // stamp. Tied: filed at the canonical access in the millisecond of the
        // change below.
        let (relaxed, strict, early, tied) = ("00000000-0000-4000-8000-00000000f0c1", "00000000-0000-4000-8000-00000000f0c2",
                                              "00000000-0000-4000-8000-00000000f0c3", "00000000-0000-4000-8000-00000000f0c4")
        try await file(f, relaxed, adjective: source & ~63, filedAt: filed)
        try await file(f, strict, adjective: with(source & ~63, trust: 4), filedAt: filed)
        try await file(f, early, adjective: captured & ~63)
        try await file(f, tied, adjective: source & ~63, filedAt: filed.addingTimeInterval(1))
        // Made after filing by an audited write with no cascade: the source public
        // and derived (trust 4), audited, and nothing cascaded.
        let changed = with(source, exportability: 32, trust: 4)
        try await stageSourceChange(f, f.source.id, to: changed, at: filed.addingTimeInterval(1))
        // Unaudited: the other drawer was raised to elevated by a write with no
        // audit event, so its trail does not replay to its row; its two facts
        // are read against it today.
        let other = f.other.adjectiveBitmap
        let unaudited = "00000000-0000-4000-8000-00000000f0c5"
        try await f.estate.store.addKGFact(KGFact(id: unaudited, subject: "s", predicate: "p", object: "o",
            sourceDrawerID: f.other.id, adjectiveBitmap: with(other & ~63, sensitivity: 48), filedAt: filed))
        _ = try await f.storage.rowStore.update(table: "drawers", values: ["adjectiveBitmap": .bitmap(with(other, sensitivity: 16))],
            where: .eq(Column(table: "drawers", name: "id"), .text(f.other.id)))
        let now = Date(timeIntervalSince1970: 1_800_000_000)
        // The four fixture facts were re-graded live by the canonical correction
        // (their floors carry bit 36) and now take the derived trust.
        #expect(try await LaxFactRegrade.backfill(storage: f.storage, now: now)
                == LaxFactRegrade.Counts(regraded: Self.regraded.count + 6, fellBack: 2, trailCleared: 3, trailClearedFields: 3),
                "the unaudited drawer's two facts fell back; the trail cleared the private exportability of relaxed, strict and early")
        func floorOf(_ id: String) async throws -> Int64? {
            KGFact.accessFloor(operational: bits(try await row(f.storage, "kg_facts", id), "operationalBitmap"))
        }
        func adjectiveOf(_ id: String) async throws -> Int64 { bits(try await row(f.storage, "kg_facts", id), "adjectiveBitmap") }
        #expect(try await floorOf(relaxed) == FactSourceRegrade.laxestAccess,
                "relaxed: equal to its source at filing, so no field is floored though it is private under a public source today")
        #expect(try await floorOf(strict) == with(FactSourceRegrade.laxestAccess, trust: 4),
                "strict: the trust it was filed stricter than its source at filing stays floored, though the source has met it")
        #expect(try await floorOf(early) == FactSourceRegrade.laxestAccess,
                "early: read at the first event, the capture, not today, so its private exportability is not floored")
        #expect(try await floorOf(tied) == with(FactSourceRegrade.laxestAccess, exportability: 0),
                "tied: a change in the filing's millisecond counts as before it, so private is floored under the public source")
        #expect(try await floorOf(unaudited) == with(0, sensitivity: 48, exportability: 0, trust: 0),
                "unaudited: read against the source today: secret and private")
        for id in [relaxed, strict, early, tied, unaudited] {
            #expect(bits(try await row(f.storage, "kg_facts", id), "operationalBitmap") & KGFact.accessFloorPerFieldMask != 0,
                    "\(id): marked per field, so a later upgrade never re-derives it")
            #expect(!FactSourceRegrade.isPublic(try await adjectiveOf(id)), "\(id): the repair never loosens")
            let reason = try await regradeEvents(f.estate, id).last?.reason ?? ""
            #expect(reason.hasSuffix(FactSourceRegrade.floorReadTodayNote) == (id == unaudited),
                    "\(id): the note names a floor read today")
            // Read against the source today, relaxed, strict and early would
            // floor their private exportability under the public source; the
            // trail cleared it, and the note names that field. Tied keeps it
            // floored and unaudited read today: neither carries the note.
            let cleared = [relaxed, strict, early].contains(id)
            #expect(reason.hasSuffix("; floor fields cleared by the source's audit trail at filing: exportability") == cleared,
                    "\(id): the note names the field the trail cleared")
            #expect(reason.contains(FactSourceRegrade.trailClearedNotePrefix) == cleared,
                    "\(id): one note, only on a cleared field")
        }
        // A second run writes nothing and counts nothing.
        let ids = Self.regraded + [relaxed, strict, early, tied, unaudited, Self.otherFact]
        var counts: [String: Int] = [:]
        for id in ids { counts[id] = try await events(f.estate, id).count }
        #expect(try await LaxFactRegrade.backfill(storage: f.storage, now: now) == LaxFactRegrade.Counts())
        for id in ids { #expect(try await events(f.estate, id).count == counts[id], "\(id): the second run writes nothing") }
        // The relaxed fact follows its source both ways; the strict one keeps its trust.
        try await regradeSource(f, "local", to: with(changed, trust: 3))
        #expect(try await adjectiveOf(relaxed) & FactSourceRegrade.accessMask == with(changed, trust: 3) & FactSourceRegrade.accessMask,
                "relaxed: public and canonical, as its source")
        let strictNow = try await adjectiveOf(strict)
        #expect(FactSourceRegrade.isPublic(strictNow), "strict: public, as its source")
        #expect((strictNow >> 18) & 63 == 4, "strict: still derived, its floored field")
        #expect(!FactSourceRegrade.isPublic(try await adjectiveOf(tied)), "tied: still private, its floored field")
        try await regradeSource(f, "local", to: with(changed, exportability: 0, trust: 3))
        #expect(!FactSourceRegrade.isPublic(try await adjectiveOf(relaxed)), "relaxed: private again, as its source")
    }
}
