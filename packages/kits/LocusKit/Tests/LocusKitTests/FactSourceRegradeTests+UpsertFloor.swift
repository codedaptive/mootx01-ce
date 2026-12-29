import Foundation
import PersistenceKit
@testable import SubstrateLib
import SubstrateTypes
import Testing
@testable import LocusKit

extension FactSourceRegradeTests {
    @Test("an upsert of a held fact row never lowers its access below its floor, recorded or not")
    func aHeldRowUpsertNeverLowersItBelowItsFloor() async throws {
        let f = try await fixture()
        let source = bits(try await row(f.storage, "drawers", f.source.id), "adjectiveBitmap")
        // Filed here secret and never re-graded: no floor recorded yet.
        try await file(f, Self.secretID, adjective: with(source & ~63, sensitivity: 48))
        var lowered = try await record(f.storage, "kg_facts", Self.secretID)
        lowered["adjectiveBitmap"] = .bitmap(source & ~63)
        _ = try await SensitivityFilteredStorage(wrapping: f.storage, ceiling: .secret, now: TestInstant.clock).rowStore.upsertSync(
            table: "kg_facts", values: lowered, conflictColumns: ["id"])
        let secret = try await row(f.storage, "kg_facts", Self.secretID)
        #expect((bits(secret, "adjectiveBitmap") >> 6) & 63 == 48, "still secret")
        #expect(KGFact.accessFloor(operational: bits(secret, "operationalBitmap")) == with(0, sensitivity: 48, exportability: 0, trust: 0),
                "the floor recorded is the field it holds stricter than its held source")
        // A floorless fact filed normal: a peer's tightened upsert, then its
        // relaxed one, leave it back at normal with the floor recorded.
        try await file(f, Self.acceptedID, adjective: source & ~63)
        let seam = SensitivityFilteredStorage(wrapping: f.storage, ceiling: .secret, now: TestInstant.clock)
        for sensitivity in [Int64(16), 0] {
            var upsert = try await record(f.storage, "kg_facts", Self.acceptedID)
            upsert["adjectiveBitmap"] = .bitmap(with(source & ~63, sensitivity: sensitivity))
            _ = try await seam.rowStore.upsertSync(table: "kg_facts", values: upsert, conflictColumns: ["id"])
        }
        let back = try await row(f.storage, "kg_facts", Self.acceptedID)
        #expect((bits(back, "adjectiveBitmap") >> 6) & 63 == 0, "back at its filed access")
        #expect(KGFact.accessFloor(operational: bits(back, "operationalBitmap")) == FactSourceRegrade.laxestAccess,
                "the floor recorded before the access moved: filed at its source's access, no field floored")
    }

    @Test("an upsert of a held fact row never lowers it below its held source, whatever its floor: neither its exportability nor a sensitivity its source was tightened to")
    func aHeldRowUpsertNeverLowersItBelowItsSource() async throws {
        let f = try await fixture()
        let seam = SensitivityFilteredStorage(wrapping: f.storage, ceiling: .secret, now: TestInstant.clock)
        let held = bits(try await row(f.storage, "kg_facts", Self.active), "adjectiveBitmap")
        // At its source's access, no floor recorded: a re-delivery sends it public.
        var upsert = try await record(f.storage, "kg_facts", Self.active)
        upsert["adjectiveBitmap"] = .bitmap(with(held, exportability: 32))
        _ = try await seam.rowStore.upsertSync(table: "kg_facts", values: upsert, conflictColumns: ["id"])
        #expect(bits(try await row(f.storage, "kg_facts", Self.active), "adjectiveBitmap") & FactSourceRegrade.accessMask
                == held & FactSourceRegrade.accessMask, "still private: never laxer than its source")
        // The source tightened to secret here; a re-delivery sends the fact normal.
        try await f.estate.mutate(rowID: f.source.id, kind: .correctSensitivity(.secret), now: filedAt)
        var lowered = try await record(f.storage, "kg_facts", Self.active)
        lowered["adjectiveBitmap"] = .bitmap(with(held, sensitivity: 0))
        _ = try await seam.rowStore.upsertSync(table: "kg_facts", values: lowered, conflictColumns: ["id"])
        #expect((bits(try await row(f.storage, "kg_facts", Self.active), "adjectiveBitmap") >> 6) & 63 == 48, "still secret, as its source")
    }

    @Test("a fact filed with floor bits in its operational bitmap is stored without them: only this device's writers record a floor")
    func theInsertMasksFloorBits() async throws {
        let f = try await fixture()
        let source = bits(try await row(f.storage, "drawers", f.source.id), "adjectiveBitmap")
        let planted = FactSourceRegrade.recordingFloor(reviewBits, access: with(0, sensitivity: 0))
        try await file(f, Self.secretID, adjective: with(source & ~63, sensitivity: 48), operational: planted)
        #expect(bits(try await row(f.storage, "kg_facts", Self.secretID), "operationalBitmap") == reviewBits,
                "bits 17-36 masked, every other bit kept")
    }
}
