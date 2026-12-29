import Foundation
import PersistenceKit
@testable import SubstrateLib
import SubstrateTypes
import Testing
@testable import LocusKit

extension FactSourceRegradeTests {
    @Test("an accepted fact arriving under a stricter held source is filed contested with one demotion event; under a laxer one it is filed as sent")
    func acceptedArrivalUnderAStricterHeldSource() async throws {
        let f = try await fixture()
        try await f.estate.mutate(rowID: f.source.id, kind: .correctTrust(.canonical), now: filedAt)
        _ = try await addAccepted(f, Self.acceptedID)
        var late = try await record(f.storage, "kg_facts", Self.acceptedID)
        let tightened = "00000000-0000-4000-8000-00000000f009"
        let relaxed = "00000000-0000-4000-8000-00000000f00a"
        late["id"] = .text(tightened)
        let sentTight = late
        late["id"] = .text(relaxed)
        let sentLax = late
        let sentBits = bits(StorageRow(values: sentTight), "adjectiveBitmap")
        var inBlock = sentTight
        let tightenedInBlock = "00000000-0000-4000-8000-00000000f00f"
        inBlock["id"] = .text(tightenedInBlock)
        let sentInBlock = inBlock
        try await f.estate.mutate(rowID: f.source.id, kind: .correctSensitivity(.elevated), now: filedAt)
        for (path, id, sent) in [("insertSync", tightened, sentTight), ("transaction", tightenedInBlock, sentInBlock)] {
            let seam = SensitivityFilteredStorage(wrapping: f.storage, now: TestInstant.clock)
            if path == "insertSync" {
                _ = try await seam.rowStore.insertSync(table: "kg_facts", values: sent)
            } else {
                try await seam.transaction(isolation: .serializable) { txn in
                    _ = try await txn.rowStore.insertSync(table: "kg_facts", values: sent)
                }
            }
            let stored = bits(try await row(f.storage, "kg_facts", id), "adjectiveBitmap")
            #expect(stored & 63 == Int64(RowState.contested.rawValue), "\(path)")
            #expect(stored >> 6 & 63 == Int64(AdjectiveSensitivity.elevated.rawValue))
            let demotion = try await demotionEvents(f.estate, id)
            #expect(demotion.count == 1 && demotion.first?.actor == FactSourceRegrade.inboundActor)
            #expect(demotion.first?.beforeBitmaps?.adjective == sentBits)
            #expect(try await regradeEvents(f.estate, id).isEmpty, "arrival writes no re-grade event")
        }
        // The held source relaxes on trust only (raw 3 -> 1): the accepted fact
        // is filed as sent, never widened.
        try await f.estate.mutate(rowID: f.source.id, kind: .correctSensitivity(.normal), now: filedAt)
        try await f.estate.mutate(rowID: f.source.id, kind: .correctTrust(.observed), now: filedAt)
        _ = try await SensitivityFilteredStorage(wrapping: f.storage, now: TestInstant.clock).rowStore.upsertSync(table: "kg_facts",
            values: sentLax, conflictColumns: ["id"])
        #expect(bits(try await row(f.storage, "kg_facts", relaxed), "adjectiveBitmap") == sentBits)
        #expect(try await events(f.estate, relaxed).isEmpty)
    }

    @Test("the upgrade backfill contests each accepted fact laxer than its source, once; a second run is a no-op")
    func backfillDemotesLaxerAcceptedFacts() async throws {
        let f = try await fixture()
        try await f.estate.mutate(rowID: f.source.id, kind: .correctTrust(.canonical), now: filedAt)
        let prior = try await addAccepted(f, Self.acceptedID)
        let current = "00000000-0000-4000-8000-00000000f00c"
        // Raise the source behind the re-grade's back, as an older estate
        // holds it; then file an accepted fact that matches it.
        let tightened = (prior & ~(63 << 6 | 63)) | (Int64(AdjectiveSensitivity.elevated.rawValue) << 6)
            | (bits(try await row(f.storage, "drawers", f.source.id), "adjectiveBitmap") & 63)
        _ = try await f.storage.rowStore.update(table: "drawers", values: ["adjectiveBitmap": .bitmap(tightened)],
            where: .eq(Column(table: "drawers", name: "id"), .text(f.source.id)))
        _ = try await addAccepted(f, current)
        let currentBefore = try await row(f.storage, "kg_facts", current)
        let now = Date(timeIntervalSince1970: 1_800_000_000)
        let activeEvents = try await events(f.estate, Self.active).count
        #expect(try await AcceptedFactRegrade.backfill(storage: f.storage, now: now) == 1)
        let stored = bits(try await row(f.storage, "kg_facts", Self.acceptedID), "adjectiveBitmap")
        #expect(stored & 63 == Int64(RowState.contested.rawValue))
        #expect(stored & FactSourceRegrade.accessMask == tightened & FactSourceRegrade.accessMask)
        let demotion = try await demotionEvents(f.estate, Self.acceptedID)
        #expect(demotion.count == 1 && demotion.first?.actor == AcceptedFactRegrade.actor)
        #expect(try await regradeEvents(f.estate, Self.acceptedID).count == 1)
        #expect(try await row(f.storage, "kg_facts", current).values == currentBefore.values, "a matching accepted fact stays")
        // Active and other facts are not this step's.
        #expect(try await events(f.estate, Self.active).count == activeEvents)
        let eventCount = try await events(f.estate, Self.acceptedID).count
        #expect(try await AcceptedFactRegrade.backfill(storage: f.storage, now: now) == 0)
        #expect(try await events(f.estate, Self.acceptedID).count == eventCount, "the second run writes nothing")
    }
}
