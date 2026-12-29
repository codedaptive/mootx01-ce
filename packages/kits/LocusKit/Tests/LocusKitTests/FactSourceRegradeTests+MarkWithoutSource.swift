import Foundation
import PersistenceKit
@testable import SubstrateLib
import SubstrateTypes
import Testing
@testable import LocusKit

extension FactSourceRegradeTests {
    // MARK: The upgrade repair marks a stored floor it has no source for

    @Test("the upgrade repair marks an active, pending or contested fact whose source is empty or names no drawer: its stored whole floor gains bit 36 and nothing else, its one regradeFromSource event records the stored bitmaps, the source-less anchor and the reason, and a second run writes nothing",
          arguments: [RowState.active, .pending, .contested], ["empty", "absent"])
    func laxFactRepairMarksAFloorWithoutASource(_ state: RowState, _ kind: String) async throws {
        let f = try await fixture()
        let sourceID = kind == "empty" ? "" : Self.absentDrawer
        let id = "00000000-0000-4000-8000-00000000f1" + String(state.rawValue) + (kind == "empty" ? "0" : "1")
        // The stored floor holds sensitivity and exportability and leaves trust
        // laxest. The review bits sit beside it and must survive the mark.
        try await plantStoredFact(f, id, sourceID: sourceID,
                                  adjective: with(Int64(state.rawValue), sensitivity: 16, trust: 2),
                                  operational: wholeFloor(with(0, sensitivity: 16, exportability: 0, trust: 0),
                                                          keeping: reviewBits | (1 << 45)))
        // Flags outside the floor and access fields must survive admission on
        // every covered state and both kinds of missing source.
        _ = try await f.storage.rowStore.update(table: "kg_facts",
            values: ["adjectiveBitmap": .bitmap(with(Int64(state.rawValue), sensitivity: 16, trust: 2) | (1 << 40)),
                     "provenanceBitmap": .bitmap(1 << 41)],
            where: .eq(Column(table: "kg_facts", name: "id"), .text(id)))
        let before = try await row(f.storage, "kg_facts", id)
        let now = Date(timeIntervalSince1970: 1_800_000_000)
        let auditBefore = try await f.storage.auditLog.count()
        // The fixture's own facts equal their source, so this run writes only the mark.
        #expect(try await LaxFactRegrade.backfill(storage: f.storage, now: now) == LaxFactRegrade.Counts(regraded: 1),
                "one fact written and counted as regraded; no floor is read against a source, so fellBack and trailCleared stay zero")
        // The reason as written, pinned here once: an empty ID prints nothing before the closing parenthesis.
        let pinned = kind == "empty"
            ? "stored whole access floor marked per field without a source (sourceDrawerID: )"
            : "stored whole access floor marked per field without a source (sourceDrawerID: 00000000-0000-4000-8000-00000000d0ff)"
        try await expectMarked(f, id, reason: pinned, before: before)
        let after = try await row(f.storage, "kg_facts", id)
        let auditAfter = try await f.storage.auditLog.count()
        #expect(auditAfter == auditBefore + 1, "the mark's event is the run's only audit growth")
        #expect(try await LaxFactRegrade.backfill(storage: f.storage, now: now) == LaxFactRegrade.Counts(),
                "a second run writes nothing and counts nothing")
        #expect(try await row(f.storage, "kg_facts", id).values == after.values, "the second run leaves the row as the mark left it")
        #expect(try await f.storage.auditLog.count() == auditAfter, "and adds no audit event")
    }

    @Test("the upgrade repair marks a stored floor as it is: a private-only floor under an elevated fact, which a derivation with no source would widen, and a floor holding undeclared access raws keep every stored bit but bit 36, and the adjective is untouched")
    func laxFactRepairMarksTheStoredFloorAsItIs() async throws {
        let f = try await fixture()
        let reconstructable = "00000000-0000-4000-8000-00000000f1b0"
        let arbitrary = "00000000-0000-4000-8000-00000000f1b1"
        let i22Floor = "00000000-0000-4000-8000-00000000f1b2"
        // Sensitivity laxest and exportability private. The fail-safe floor rebuilt
        // from the fact's own access with no source would floor sensitivity (16) and
        // trust (2) as well; the mark keeps the stored floor, which floors neither.
        let privateOnly = with(FactSourceRegrade.laxestAccess, exportability: 0)
        // Undeclared raws in each floor field (sensitivity 5, exportability 1,
        // trust 63): the repair neither reads them nor clamps them.
        let undeclared = with(0, sensitivity: 5, exportability: 1, trust: 63)
        try await plantStoredFact(f, reconstructable, sourceID: "", adjective: with(0, sensitivity: 16, trust: 2),
                                  operational: wholeFloor(privateOnly, keeping: reviewBits))
        try await plantStoredFact(f, arbitrary, sourceID: Self.absentDrawer,
                                  adjective: with(Int64(RowState.pending.rawValue), sensitivity: 16),
                                  operational: wholeFloor(undeclared, keeping: reviewBits))
        // The adjective is valid; only the opaque stored floor has secret +
        // public. Admission must not normalize or reject that floor payload.
        try await plantStoredFact(f, i22Floor, sourceID: "", adjective: with(0, sensitivity: 16),
                                  operational: wholeFloor(with(0, sensitivity: 48, exportability: 32), keeping: reviewBits))
        var before: [String: StorageRow] = [:]
        for id in [reconstructable, arbitrary, i22Floor] { before[id] = try await row(f.storage, "kg_facts", id) }
        #expect(try await LaxFactRegrade.backfill(storage: f.storage, now: Date(timeIntervalSince1970: 1_800_000_000))
                == LaxFactRegrade.Counts(regraded: 3), "all three stored floors are marked and counted")
        try await expectMarked(f, reconstructable, reason: Self.markReason(""), before: before[reconstructable]!)
        try await expectMarked(f, arbitrary, reason: Self.markReason(Self.absentDrawer), before: before[arbitrary]!)
        try await expectMarked(f, i22Floor, reason: Self.markReason(""), before: before[i22Floor]!)
        for id in [reconstructable, arbitrary, i22Floor] {
            #expect(KGFact.accessFloor(operational: bits(try await row(f.storage, "kg_facts", id), "operationalBitmap"))
                    == KGFact.accessFloor(operational: bits(before[id]!, "operationalBitmap")),
                    "\(id): the floor is the stored one, read as stored")
        }
    }

    @Test("the upgrade repair marks nothing outside its scope: a covered fact with no recorded floor, one already marked per field, an accepted fact and a withdrawn fact keep their rows and write no event, whatever their source")
    func laxFactRepairLeavesFactsOutsideTheMarkUntouched() async throws {
        let f = try await fixture()
        let noFloor = "00000000-0000-4000-8000-00000000f1c0"
        let markedAlready = "00000000-0000-4000-8000-00000000f1c1"
        let accepted = "00000000-0000-4000-8000-00000000f1c2"
        let withdrawn = "00000000-0000-4000-8000-00000000f1c3"
        let access = with(0, sensitivity: 16)
        // Active, empty source, no floor recorded (bit 17 clear).
        try await plantStoredFact(f, noFloor, sourceID: "", adjective: with(0, sensitivity: 16, trust: 2),
                                  operational: reviewBits)
        // Pending, empty source, floor recorded and marked (bit 36 set).
        try await plantStoredFact(f, markedAlready, sourceID: "",
                                  adjective: with(Int64(RowState.pending.rawValue), sensitivity: 16),
                                  operational: FactSourceRegrade.recordingFloor(reviewBits, access: access))
        // Accepted, empty source, whole floor: accepted facts belong to
        // `AcceptedFactRegrade`, not to this repair.
        try await plantStoredFact(f, accepted, sourceID: "",
                                  adjective: with(Int64(RowState.accepted.rawValue), sensitivity: 16, trust: 3),
                                  operational: wholeFloor(access, keeping: reviewBits))
        // Withdrawn, absent source, whole floor: a retired state is never re-graded.
        try await plantStoredFact(f, withdrawn, sourceID: Self.absentDrawer,
                                  adjective: with(Int64(RowState.withdrawn.rawValue), sensitivity: 16),
                                  operational: wholeFloor(access, keeping: reviewBits))
        let ids = [noFloor, markedAlready, accepted, withdrawn]
        var before: [String: StorageRow] = [:]
        for id in ids { before[id] = try await row(f.storage, "kg_facts", id) }
        let auditBefore = try await f.storage.auditLog.count()
        #expect(try await LaxFactRegrade.backfill(storage: f.storage, now: Date(timeIntervalSince1970: 1_800_000_000))
                == LaxFactRegrade.Counts(), "no fact is written or counted")
        for id in ids {
            #expect(try await row(f.storage, "kg_facts", id).values == before[id]!.values, "\(id): the row is unchanged")
            #expect(try await events(f.estate, id).isEmpty, "\(id): no event")
        }
        #expect(try await f.storage.auditLog.count() == auditBefore, "the run adds no audit event")
    }
}
