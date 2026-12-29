import Foundation
import PersistenceKit
@testable import SubstrateLib
import SubstrateTypes
import Testing
@testable import LocusKit

extension FactSourceRegradeTests {
    @Test("the upgrade repair re-derives a recorded all-field floor per field against the source at filing time: a field the fact was not filed stricter than is cleared, a demoted fact keeps its floor whole (recorded or not); a second run is a no-op")
    func laxFactRepairReDerivesRecordedFloors() async throws {
        let f = try await fixture()
        try await f.estate.mutate(rowID: f.source.id, kind: .correctTrust(.canonical), now: filedAt)
        let accepted = try await addAccepted(f, Self.acceptedID)
        let unrecordedDemoted = "00000000-0000-4000-8000-00000000f0b3"
        _ = try await addAccepted(f, unrecordedDemoted)
        // A tightening demotes the accepted fact (its floor is the accepted
        // access) and a relaxation follows.
        try await f.estate.mutate(rowID: f.source.id, kind: .correctSensitivity(.elevated), now: filedAt)
        try await f.estate.mutate(rowID: f.source.id, kind: .correctSensitivity(.normal), now: filedAt)
        let demotedOperational = bits(try await row(f.storage, "kg_facts", Self.acceptedID), "operationalBitmap")
        #expect(KGFact.accessFloor(operational: demotedOperational) == accepted & FactSourceRegrade.accessMask)
        // Two floor layouts the repair reads: a whole floor (bit 36 clear), or no
        // floor recorded on a demotion.
        _ = try await f.storage.rowStore.update(table: "kg_facts",
            values: ["operationalBitmap": .bitmap(demotedOperational & ~KGFact.accessFloorPerFieldMask)],
            where: .eq(Column(table: "kg_facts", name: "id"), .text(Self.acceptedID)))
        _ = try await f.storage.rowStore.update(table: "kg_facts",
            values: ["operationalBitmap": .bitmap(demotedOperational & ~KGFact.accessFloorMask)],
            where: .eq(Column(table: "kg_facts", name: "id"), .text(unrecordedDemoted)))
        let source = bits(try await row(f.storage, "drawers", f.source.id), "adjectiveBitmap")
        // Held: filed private with the all-field floor recorded as its filed
        // access, and the source made public since by an audited write with no
        // cascade (the floor stopped it). The source's trail at the fact's
        // filing is its last correction: private, the fact's own access.
        let held = "00000000-0000-4000-8000-00000000f0b1"
        let filed = try await trailEnd(f).addingTimeInterval(1)
        try await file(f, held, adjective: source & ~63, filedAt: filed)
        // A whole floor: bit 17 set, bit 36 clear.
        func plant(_ id: String, floor: Int64) async throws {
            _ = try await f.storage.rowStore.update(table: "kg_facts",
                values: ["operationalBitmap": .bitmap(FactSourceRegrade.recordingFloor(0, access: floor)
                                                       & ~KGFact.accessFloorPerFieldMask)],
                where: .eq(Column(table: "kg_facts", name: "id"), .text(id)))
        }
        try await plant(held, floor: source)
        let publicSource = with(source, exportability: 32)
        try await stageSourceChange(f, f.source.id, to: publicSource, at: filed.addingTimeInterval(1))
        // Cleared: filed public under the public source, the all-field floor
        // recorded as that access.
        let cleared = "00000000-0000-4000-8000-00000000f0b2"
        try await file(f, cleared, adjective: publicSource & ~63, filedAt: filed.addingTimeInterval(2))
        try await plant(cleared, floor: publicSource)
        var before: [String: StorageRow] = [:]
        for id in [held, cleared, Self.acceptedID, unrecordedDemoted] { before[id] = try await row(f.storage, "kg_facts", id) }
        let now = Date(timeIntervalSince1970: 1_800_000_000)
        #expect(try await LaxFactRegrade.backfill(storage: f.storage, now: now) == LaxFactRegrade.Counts(regraded: 4, trailCleared: 1, trailClearedFields: 1),
                "the two re-derived floors, the demoted floor marked, the unrecorded demotion's floor recorded; held's private exportability cleared by the trail")
        let heldRow = try await row(f.storage, "kg_facts", held)
        #expect(bits(heldRow, "adjectiveBitmap") == bits(before[held]!, "adjectiveBitmap"), "held: its access is not loosened")
        #expect(KGFact.accessFloor(operational: bits(heldRow, "operationalBitmap")) == FactSourceRegrade.laxestAccess,
                "held: filed at its source's access at filing time, so no field is floored")
        let clearedRow = try await row(f.storage, "kg_facts", cleared)
        #expect(bits(clearedRow, "adjectiveBitmap") == bits(before[cleared]!, "adjectiveBitmap"))
        #expect(KGFact.accessFloor(operational: bits(clearedRow, "operationalBitmap")) == FactSourceRegrade.laxestAccess,
                "cleared: no field stricter than the source")
        for id in [held, cleared] {
            let event = try #require(try await regradeEvents(f.estate, id).last)
            // Held: read against the public source today, its private
            // exportability would be floored; the trail cleared it, and the
            // note names it.
            let note = id == held ? "; floor fields cleared by the source's audit trail at filing: exportability" : ""
            #expect(event.actor == LaxFactRegrade.actor && event.reason == FactSourceRegrade.floorRecordedReason(f.source.id) + note,
                    "\(id): one event naming the floor re-derivation, and on held the field the trail cleared")
            #expect(event.beforeBitmaps?.operational == bits(before[id]!, "operationalBitmap"))
            #expect(event.afterBitmaps.operational == bits(try await row(f.storage, "kg_facts", id), "operationalBitmap"))
        }
        for id in [Self.acceptedID, unrecordedDemoted] {
            let demoted = try await row(f.storage, "kg_facts", id)
            #expect(bits(demoted, "adjectiveBitmap") == bits(before[id]!, "adjectiveBitmap"), "\(id): access unchanged")
            #expect(KGFact.accessFloor(operational: bits(demoted, "operationalBitmap")) == accepted & FactSourceRegrade.accessMask,
                    "\(id): the demoted fact's floor is its accepted access, whole")
            #expect(bits(demoted, "operationalBitmap") & KGFact.accessFloorPerFieldMask != 0, "\(id): marked per field")
        }
        var counts: [String: Int] = [:]
        for id in [held, cleared, Self.acceptedID, unrecordedDemoted] { counts[id] = try await events(f.estate, id).count }
        #expect(try await LaxFactRegrade.backfill(storage: f.storage, now: now) == LaxFactRegrade.Counts())
        for id in [held, cleared, Self.acceptedID, unrecordedDemoted] {
            #expect(try await events(f.estate, id).count == counts[id], "\(id): the second run writes nothing")
        }
        // A relaxation below the accepted trust never takes a demoted fact below it.
        try await f.estate.mutate(rowID: f.source.id, kind: .correctTrust(.observed), now: filedAt)
        for id in [Self.acceptedID, unrecordedDemoted] {
            #expect((bits(try await row(f.storage, "kg_facts", id), "adjectiveBitmap") >> 18) & 63 >= (accepted >> 18) & 63,
                    "\(id): never less trusted than it was accepted")
        }
    }
}
