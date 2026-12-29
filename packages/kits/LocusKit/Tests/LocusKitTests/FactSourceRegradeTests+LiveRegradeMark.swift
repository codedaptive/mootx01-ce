import Foundation
import PersistenceKit
@testable import SubstrateLib
import SubstrateTypes
import Testing
@testable import LocusKit

extension FactSourceRegradeTests {
    @Test("a live re-grade marks a stored whole floor per field (S-289): bit 36 set, no other operational bit moved, a later upgrade repair leaves it, and a relaxation keeps every floored field")
    func aLiveRegradeMarksAStoredWholeFloor() async throws {
        let f = try await fixture()
        let source = bits(try await row(f.storage, "drawers", f.source.id), "adjectiveBitmap")
        // Filed elevated under a normal source, with a whole floor (every field,
        // bit 36 clear), as only the 2026-10-07 dev builds wrote it.
        let filed = with(source & ~63, sensitivity: 16)
        try await file(f, Self.secretID, adjective: filed)
        _ = try await f.storage.rowStore.update(table: "kg_facts",
            values: ["operationalBitmap": .bitmap(FactSourceRegrade.recordingFloor(0, access: filed)
                                                   & ~KGFact.accessFloorPerFieldMask)],
            where: .eq(Column(table: "kg_facts", name: "id"), .text(Self.secretID)))
        let planted = bits(try await row(f.storage, "kg_facts", Self.secretID), "operationalBitmap")
        // A live re-grade: the trust tightened to ambient writes the fact.
        try await f.estate.mutate(rowID: f.source.id, kind: .correctTrust(.ambient), now: filedAt)
        let regraded = try await row(f.storage, "kg_facts", Self.secretID)
        #expect((bits(regraded, "adjectiveBitmap") >> 18) & 63 == 6, "the re-grade wrote the fact")
        #expect(KGFact.accessFloor(operational: bits(regraded, "operationalBitmap")) == filed & FactSourceRegrade.accessMask,
                "the floor's fields as stored")
        #expect(bits(regraded, "operationalBitmap") == planted | KGFact.accessFloorPerFieldMask,
                "marked per field: bit 36 set, every other operational bit as stored")
        // The upgrade repair never re-derives a marked floor.
        let marked = try await record(f.storage, "kg_facts", Self.secretID)
        _ = try await LaxFactRegrade.backfill(storage: f.storage, now: Date(timeIntervalSince1970: 1_800_000_000))
        #expect(try await record(f.storage, "kg_facts", Self.secretID) == marked, "the repair leaves the marked floor")
        // Made public, and the trust back: every field of the whole floor holds.
        try await regradeSource(f, "local", to: with(source, exportability: 32))
        let fact = bits(try await row(f.storage, "kg_facts", Self.secretID), "adjectiveBitmap")
        #expect(!FactSourceRegrade.isPublic(fact), "still private, its floored exportability")
        #expect((fact >> 6) & 63 == 16, "still elevated, its floored sensitivity")
    }

    @Test("an accepted fact's stored whole floor that both upgrade repairs leave, then demoted to contested by a peer's held-row upsert, is marked by the next live re-grade with every field as strict as stored (S-289)")
    func aSyncDemotedAcceptedWholeFloorIsMarkedByTheLiveRegrade() async throws {
        let f = try await fixture()
        // An accepted fact needs a canonical source (S-1); elevated, so the
        // floor holds a field stricter than the laxest.
        try await f.estate.mutate(rowID: f.source.id, kind: .correctTrust(.canonical), now: filedAt)
        try await f.estate.mutate(rowID: f.source.id, kind: .correctSensitivity(.elevated), now: filedAt)
        let accepted = try await addAccepted(f, Self.acceptedID)
        let held = bits(try await row(f.storage, "kg_facts", Self.acceptedID), "operationalBitmap")
        _ = try await f.storage.rowStore.update(table: "kg_facts",
            values: ["operationalBitmap": .bitmap(FactSourceRegrade.recordingFloor(held, access: accepted)
                                                   & ~KGFact.accessFloorPerFieldMask)],
            where: .eq(Column(table: "kg_facts", name: "id"), .text(Self.acceptedID)))
        let floor = accepted & FactSourceRegrade.accessMask
        // Both upgrade repairs leave an accepted fact's whole floor as stored.
        let planted = try await record(f.storage, "kg_facts", Self.acceptedID)
        let now = Date(timeIntervalSince1970: 1_800_000_000)
        #expect(try await AcceptedFactRegrade.backfill(storage: f.storage, now: now) == 0)
        _ = try await LaxFactRegrade.backfill(storage: f.storage, now: now)
        #expect(try await record(f.storage, "kg_facts", Self.acceptedID) == planted, "both repairs leave it")
        // A peer's re-delivery of the held row, contested, at the same access.
        var upsert = planted
        upsert["adjectiveBitmap"] = .bitmap((accepted & ~FactSourceRegrade.stateField) | Int64(RowState.contested.rawValue))
        _ = try await SensitivityFilteredStorage(wrapping: f.storage, ceiling: .secret, now: TestInstant.clock).rowStore.upsertSync(
            table: "kg_facts", values: upsert, conflictColumns: ["id"])
        let demoted = try await row(f.storage, "kg_facts", Self.acceptedID)
        let demotedOperational = bits(demoted, "operationalBitmap")
        #expect(bits(demoted, "adjectiveBitmap") & FactSourceRegrade.stateField == Int64(RowState.contested.rawValue),
                "contested by the peer's upsert")
        #expect(demotedOperational & KGFact.accessFloorRecordedMask != 0, "the whole floor still recorded")
        #expect(demotedOperational & KGFact.accessFloorPerFieldMask == 0, "and still unmarked")
        #expect(KGFact.accessFloor(operational: demotedOperational) == floor, "its payload as planted")
        // The next live re-grade writes the contested fact: trust tightened to ambient.
        try await f.estate.mutate(rowID: f.source.id, kind: .correctTrust(.ambient), now: filedAt)
        let regraded = try await row(f.storage, "kg_facts", Self.acceptedID)
        let adjective = bits(regraded, "adjectiveBitmap")
        #expect(adjective != bits(demoted, "adjectiveBitmap"), "the re-grade wrote the fact")
        #expect(KGFact.accessFloor(operational: bits(regraded, "operationalBitmap")) == floor, "the floor's fields as stored")
        #expect(bits(regraded, "operationalBitmap") == demotedOperational | KGFact.accessFloorPerFieldMask,
                "marked per field: bit 36 set, every other operational bit as stored")
        func atLeastAsStrictAsTheFloor(_ fact: Int64, _ label: String) {
            #expect(FactSourceRegrade.sensitivityRank(fact) >= FactSourceRegrade.sensitivityRank(floor), "\(label): sensitivity")
            #expect(FactSourceRegrade.isPublic(floor) || !FactSourceRegrade.isPublic(fact), "\(label): exportability")
            #expect((fact >> 18) & 63 >= (floor >> 18) & 63, "\(label): trust")
        }
        atLeastAsStrictAsTheFloor(adjective, "after the re-grade")
        // Relaxed back to a normal, canonical source: every floored field holds.
        try await f.estate.mutate(rowID: f.source.id, kind: .correctSensitivity(.normal), now: filedAt)
        try await f.estate.mutate(rowID: f.source.id, kind: .correctTrust(.canonical), now: filedAt)
        let relaxed = bits(try await row(f.storage, "kg_facts", Self.acceptedID), "adjectiveBitmap")
        atLeastAsStrictAsTheFloor(relaxed, "after the relaxation")
        #expect((relaxed >> 6) & 63 == 16, "still elevated, its floored sensitivity")
    }
}
