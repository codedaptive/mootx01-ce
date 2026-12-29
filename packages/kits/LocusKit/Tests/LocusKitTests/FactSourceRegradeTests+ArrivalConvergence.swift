import Foundation
import PersistenceKit
@testable import SubstrateLib
import SubstrateTypes
import Testing
@testable import LocusKit

extension FactSourceRegradeTests {
    @Test("receivers agree after a relaxation, fact or drawer first, sent a floor or not, sent the insert-time row; the stale-source case stays stricter, fail-safe")
    func receiversConvergeAfterARelaxation() async throws {
        let a = try await fixture()
        try await a.estate.mutate(rowID: a.source.id, kind: .correctSensitivity(.elevated), now: filedAt)
        let fact = try await record(a.storage, "kg_facts", Self.active)
        let tightened = try await record(a.storage, "drawers", a.source.id)
        try await a.estate.mutate(rowID: a.source.id, kind: .correctSensitivity(.normal), now: filedAt)
        let relaxed = try await record(a.storage, "drawers", a.source.id)
        let origin = bits(try await row(a.storage, "kg_facts", Self.active), "adjectiveBitmap")
        #expect((origin >> 6) & 63 == 0, "the filing device relaxes back to the filed access")
        var unfloored = fact
        unfloored["operationalBitmap"] = .bitmap(bits(StorageRow(values: fact), "operationalBitmap") & ~KGFact.accessFloorMask)
        // The row as an append-only insert sends it: the filing access, no floor bits.
        var insertTime = try await record(a.storage, "kg_facts", Self.active)
        insertTime["adjectiveBitmap"] = .bitmap(origin)
        insertTime["operationalBitmap"] = .bitmap(bits(StorageRow(values: insertTime), "operationalBitmap") & ~KGFact.accessFloorMask)
        for (label, sent, drawerFirst) in [("fact first", fact, false), ("drawer first", fact, true),
                                           ("no sender floor", unfloored, false), ("insert-time row", insertTime, false)] {
            let url = TestStorage.tempURL()
            let storageB = TestStorage.sqlite(url)
            _ = try await Estate.create(storage: storageB, owner: OwnerCredentials(ownerIdentifier: "test-owner"),
                now: filedAt)
            let seam = SensitivityFilteredStorage(wrapping: storageB, ceiling: .secret, now: TestInstant.clock)
            if drawerFirst { _ = try await seam.rowStore.upsertSync(table: "drawers", values: tightened, conflictColumns: ["id"]) }
            _ = try await seam.rowStore.insertSync(table: "kg_facts", values: sent)
            if !drawerFirst { _ = try await seam.rowStore.upsertSync(table: "drawers", values: tightened, conflictColumns: ["id"]) }
            #expect((bits(try await row(storageB, "kg_facts", Self.active), "adjectiveBitmap") >> 6) & 63 == 16,
                    "\(label): elevated while the source is")
            _ = try await seam.rowStore.upsertSync(table: "drawers", values: relaxed, conflictColumns: ["id"])
            #expect(bits(try await row(storageB, "kg_facts", Self.active), "adjectiveBitmap") & FactSourceRegrade.accessMask
                    == origin & FactSourceRegrade.accessMask, "\(label): the receiver agrees with the filing device")
        }
        // The fail-safe divergence (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE,
        // Convergence): the receiver holds the source as it was before the
        // tightening when the tightened fact arrives, so it floors the
        // tightened field and stays stricter after the relaxation.
        let url = TestStorage.tempURL()
        let storageC = TestStorage.sqlite(url)
        _ = try await Estate.create(storage: storageC, owner: OwnerCredentials(ownerIdentifier: "test-owner"),
            now: filedAt)
        let seam = SensitivityFilteredStorage(wrapping: storageC, ceiling: .secret, now: TestInstant.clock)
        _ = try await seam.rowStore.upsertSync(table: "drawers", values: relaxed, conflictColumns: ["id"])
        _ = try await seam.rowStore.insertSync(table: "kg_facts", values: unfloored)
        _ = try await seam.rowStore.upsertSync(table: "drawers", values: tightened, conflictColumns: ["id"])
        _ = try await seam.rowStore.upsertSync(table: "drawers", values: relaxed, conflictColumns: ["id"])
        #expect((bits(try await row(storageC, "kg_facts", Self.active), "adjectiveBitmap") >> 6) & 63 == 16,
                "pinned: stricter than the filing device, never laxer")
    }

    @Test("a later upgrade never re-derives a floor this build recorded: an arrival's floor survives a source tightening, a second upgrade and a relaxation")
    func aPerFieldFloorSurvivesALaterUpgrade() async throws {
        let f = try await fixture()
        let source = bits(try await row(f.storage, "drawers", f.source.id), "adjectiveBitmap")
        var sent = try await record(f.storage, "kg_facts", Self.active)
        sent["id"] = .text(Self.secretID)
        sent["adjectiveBitmap"] = .bitmap(with(source & ~63, sensitivity: 48))
        sent["operationalBitmap"] = .bitmap(0)
        _ = try await SensitivityFilteredStorage(wrapping: f.storage, ceiling: .secret, now: TestInstant.clock).rowStore.insertSync(table: "kg_facts", values: sent)
        let now = Date(timeIntervalSince1970: 1_800_000_000)
        _ = try await LaxFactRegrade.backfill(storage: f.storage, now: now)
        try await f.estate.mutate(rowID: f.source.id, kind: .correctSensitivity(.secret), now: filedAt)
        _ = try await LaxFactRegrade.backfill(storage: f.storage, now: now)
        try await f.estate.mutate(rowID: f.source.id, kind: .correctSensitivity(.normal), now: filedAt)
        let fact = try await row(f.storage, "kg_facts", Self.secretID)
        #expect((bits(fact, "adjectiveBitmap") >> 6) & 63 == 48, "still secret: its arrival floor survived the upgrade")
        #expect(KGFact.accessFloor(operational: bits(fact, "operationalBitmap")) == with(0, sensitivity: 48, exportability: 0, trust: 0))
    }

    @Test("an arrival records the same floor, trust included, whether the fact or its drawer lands first; the sender's trust is never floored")
    func anArrivalsFloorIsTheSameInEitherOrder() async throws {
        let a = try await fixture()
        let drawer = try await record(a.storage, "drawers", a.source.id)
        let source = bits(StorageRow(values: drawer), "adjectiveBitmap")
        var fact = try await record(a.storage, "kg_facts", Self.active)
        // Sent less trusted than the source (raw 5 against the source's own).
        fact["adjectiveBitmap"] = .bitmap(with(source & ~63, trust: 5))
        fact["operationalBitmap"] = .bitmap(0)
        var floors: [Int64?] = []
        var filed: [Int64] = []
        for drawerFirst in [false, true] {
            let url = TestStorage.tempURL()
            let storageB = TestStorage.sqlite(url)
            _ = try await Estate.create(storage: storageB, owner: OwnerCredentials(ownerIdentifier: "test-owner"),
                now: filedAt)
            let seam = SensitivityFilteredStorage(wrapping: storageB, ceiling: .secret, now: TestInstant.clock)
            if drawerFirst { _ = try await seam.rowStore.upsertSync(table: "drawers", values: drawer, conflictColumns: ["id"]) }
            _ = try await seam.rowStore.insertSync(table: "kg_facts", values: fact)
            if !drawerFirst { _ = try await seam.rowStore.upsertSync(table: "drawers", values: drawer, conflictColumns: ["id"]) }
            let stored = try await row(storageB, "kg_facts", Self.active)
            floors.append(KGFact.accessFloor(operational: bits(stored, "operationalBitmap")))
            filed.append(bits(stored, "adjectiveBitmap"))
        }
        #expect(floors[0] == floors[1], "the same floor in either order")
        #expect(filed[0] == filed[1], "filed the same in either order")
        #expect(floors[0].map { ($0 >> 18) & 63 } == 0, "trust is not floored")
        #expect((filed[0] >> 18) & 63 == (source >> 18) & 63, "the held trust")
    }
}
