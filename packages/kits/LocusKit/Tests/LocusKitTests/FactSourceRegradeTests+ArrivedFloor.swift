import Foundation
import PersistenceKit
@testable import SubstrateLib
import SubstrateTypes
import Testing
@testable import LocusKit

extension FactSourceRegradeTests {
    @Test("a fact that arrived secret under a held normal source keeps that floor through a peer's and a local re-grade; a peer's looser floor never loosens it, and a held row's floor is never rewritten")
    func anArrivedFactKeepsTheFloorItWasFiledWith() async throws {
        let f = try await fixture()
        let source = bits(try await row(f.storage, "drawers", f.source.id), "adjectiveBitmap")
        var sent = try await record(f.storage, "kg_facts", Self.active)
        sent["id"] = .text(Self.secretID)
        sent["adjectiveBitmap"] = .bitmap(with(source & ~63, sensitivity: 48))
        // The peer claims no floor on any field; the arrival rule's fields stand.
        sent["operationalBitmap"] = .bitmap(FactSourceRegrade.recordingFloor(0, access: FactSourceRegrade.laxestAccess))
        _ = try await SensitivityFilteredStorage(wrapping: f.storage, ceiling: .secret, now: TestInstant.clock).rowStore.insertSync(table: "kg_facts", values: sent)
        var fact = try await row(f.storage, "kg_facts", Self.secretID)
        #expect((bits(fact, "adjectiveBitmap") >> 6) & 63 == 48, "filed secret")
        #expect(KGFact.accessFloor(operational: bits(fact, "operationalBitmap")) == with(0, sensitivity: 48, exportability: 0, trust: 0),
                "the floor is the field it arrived stricter than its held source")
        try await deliverSource(f, adjective: with(source, exportability: 32))
        try await f.estate.mutate(rowID: f.source.id, kind: .correctTrust(.derived), now: filedAt)
        try await f.estate.mutate(rowID: f.source.id, kind: .correctTrust(Trust(rawValue: Int((source >> 18) & 63))!), now: filedAt)
        fact = try await row(f.storage, "kg_facts", Self.secretID)
        #expect((bits(fact, "adjectiveBitmap") >> 6) & 63 == 48, "still secret")
        #expect(!FactSourceRegrade.isPublic(bits(fact, "adjectiveBitmap")), "still private")
        // A held row's floor is never rewritten by a peer's upsert.
        var again = try await record(f.storage, "kg_facts", Self.secretID)
        again["operationalBitmap"] = .bitmap(0)
        _ = try await SensitivityFilteredStorage(wrapping: f.storage, ceiling: .secret, now: TestInstant.clock).rowStore.upsertSync(table: "kg_facts",
            values: again, conflictColumns: ["id"])
        #expect(bits(try await row(f.storage, "kg_facts", Self.secretID), "operationalBitmap") & KGFact.accessFloorMask
                == bits(fact, "operationalBitmap") & KGFact.accessFloorMask)
    }

    @Test("an arriving fact's floor is the stricter of the sender's floor and the fields it arrived stricter than its held source; a sender floor that is not a tier or is secret and public is refused, and nothing is written")
    func anArrivalTakesTheSendersFloorThroughTheRule() async throws {
        let f = try await fixture()
        let source = bits(try await row(f.storage, "drawers", f.source.id), "adjectiveBitmap")
        let seam = SensitivityFilteredStorage(wrapping: f.storage, ceiling: .secret, now: TestInstant.clock)
        // Sent at the held source's access, with the sender's floor on
        // sensitivity (elevated) and trust (raw 5): the sensitivity is taken
        // and the row filed at it; the trust is not (the arrival rule files
        // the held trust, `withoutTrust`).
        var sent = try await record(f.storage, "kg_facts", Self.active)
        sent["id"] = .text(Self.secretID)
        sent["adjectiveBitmap"] = .bitmap(source & ~63)
        sent["operationalBitmap"] = .bitmap(FactSourceRegrade.recordingFloor(0,
            access: with(0, sensitivity: 16, exportability: 32, trust: 5)))
        _ = try await seam.rowStore.insertSync(table: "kg_facts", values: sent)
        let fact = try await row(f.storage, "kg_facts", Self.secretID)
        #expect(KGFact.accessFloor(operational: bits(fact, "operationalBitmap")) == with(0, sensitivity: 16, exportability: 32, trust: 0))
        #expect((bits(fact, "adjectiveBitmap") >> 6) & 63 == 16, "filed at its floor's sensitivity")
        #expect((bits(fact, "adjectiveBitmap") >> 18) & 63 == (source >> 18) & 63, "the held trust, not the sender's")
        // A sent floor bitmap with bit 17 clear is no floor: its bits are cleared.
        var stray = try await record(f.storage, "kg_facts", Self.active)
        stray["id"] = .text(Self.acceptedID)
        stray["adjectiveBitmap"] = .bitmap(source & ~63)
        stray["operationalBitmap"] = .bitmap(FactSourceRegrade.recordingFloor(reviewBits, access: with(0, sensitivity: 48))
                                              & ~KGFact.accessFloorRecordedMask)
        _ = try await seam.rowStore.insertSync(table: "kg_facts", values: stray)
        #expect(KGFact.accessFloor(operational: bits(try await row(f.storage, "kg_facts", Self.acceptedID), "operationalBitmap"))
                == FactSourceRegrade.laxestAccess, "no floor field: filed at its held source's access")
        // Refusals: a floor sensitivity between the tiers, and secret with public.
        let refused = "00000000-0000-4000-8000-00000000f0aa"
        for floorBits in [with(0, sensitivity: 20), with(0, sensitivity: 48, exportability: 32)] {
            var bad = try await record(f.storage, "kg_facts", Self.active)
            bad["id"] = .text(refused)
            bad["operationalBitmap"] = .bitmap(KGFact.accessFloorRecordedMask | ((floorBits & FactSourceRegrade.accessMask) << 12))
            await #expect(throws: StorageError.self) {
                _ = try await seam.rowStore.insertSync(table: "kg_facts", values: bad)
            }
            #expect(try await f.storage.rowStore.query(table: "kg_facts",
                where: .eq(Column(table: "kg_facts", name: "id"), .text(refused)), orderBy: [], limit: 1, offset: nil).isEmpty)
        }
    }

    @Test("the receiver's trust agreement also accepts the stored floor's trust when that floor holds one: a floor trust at its laxest excuses nothing")
    func storedAccessAgreementWithAFloor() {
        func adjective(_ sensitivity: Int64, _ exportability: Int64, _ trust: Int64, state: Int64 = 0) -> Int64 {
            (sensitivity << 6) | (exportability << 12) | (trust << 18) | state
        }
        let artifact = adjective(16, 0, 3)
        // Filed here under a held trust of 4, the source since relaxed to 1:
        // the fact keeps its floor's trust, which is neither side's.
        let stored = adjective(16, 0, 4)
        #expect(!KGFact.storedAccessAgrees(stored: stored, artifact: artifact, sourceAdjective: adjective(16, 0, 1)))
        #expect(KGFact.storedAccessAgrees(stored: stored, artifact: artifact, sourceAdjective: adjective(16, 0, 1),
                                          floor: adjective(16, 0, 4)))
        // A floor whose trust is unfloored (raw 0) never excuses a trust of 0.
        #expect(!KGFact.storedAccessAgrees(stored: adjective(16, 0, 0), artifact: artifact, sourceAdjective: adjective(16, 0, 1),
                                           floor: adjective(16, 32, 0)))
        // The floor never excuses a laxer sensitivity or exportability.
        #expect(!KGFact.storedAccessAgrees(stored: adjective(0, 0, 4), artifact: artifact, sourceAdjective: adjective(0, 0, 1),
                                           floor: adjective(0, 0, 4)))
        #expect(!KGFact.storedAccessAgrees(stored: adjective(16, 32, 4), artifact: artifact,
                                           sourceAdjective: adjective(16, 32, 1), floor: adjective(16, 32, 4)))
    }

    @Test("a fact sent secret and public (I-22) is refused at the seam and nothing is written; the public source's next correction still commits")
    func aSecretAndPublicArrivalIsRefused() async throws {
        let f = try await fixture()
        try await f.estate.mutate(rowID: f.source.id, kind: .correctExportability(.public_), now: filedAt)
        let source = bits(try await row(f.storage, "drawers", f.source.id), "adjectiveBitmap")
        var sent = try await record(f.storage, "kg_facts", Self.active)
        sent["id"] = .text(Self.secretID)
        sent["adjectiveBitmap"] = .bitmap(with(source & ~63, sensitivity: 48, exportability: 32))
        let seam = SensitivityFilteredStorage(wrapping: f.storage, ceiling: .secret, now: TestInstant.clock)
        await #expect(throws: StorageError.self) {
            _ = try await seam.rowStore.insertSync(table: "kg_facts", values: sent)
        }
        #expect(try await f.storage.rowStore.query(table: "kg_facts",
            where: .eq(Column(table: "kg_facts", name: "id"), .text(Self.secretID)), orderBy: [], limit: 1, offset: nil).isEmpty)
        try await f.estate.mutate(rowID: f.source.id, kind: .correctTrust(.derived), now: filedAt)
        #expect((bits(try await row(f.storage, "drawers", f.source.id), "adjectiveBitmap") >> 18) & 63 == 4,
                "the correction commits")
    }
}
