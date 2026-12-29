import Foundation
import PersistenceKit
@testable import SubstrateLib
import SubstrateTypes
import Testing
@testable import LocusKit

extension FactSourceRegradeTests {
    @Test("a correction naming the held value on a withdrawn drawer is refused, as any other value is")
    func heldValueOnAWithdrawnDrawerIsRefused() async throws {
        let f = try await fixture()
        try await f.estate.withdraw(rowID: f.other.id, now: filedAt)
        let held = try #require(try await f.estate._peekDrawer(id: f.other.id))
        await #expect(throws: (any Error).self) {
            try await f.estate.mutate(rowID: f.other.id, kind: .correctSensitivity(held.adjectiveSensitivity), now: filedAt)
        }
        await #expect(throws: (any Error).self) {
            try await f.estate.mutate(rowID: f.other.id, kind: .correctTrust(held.trust), now: filedAt)
        }
    }

    @Test("a fact already at the source's access keeps its access and bits 24-63; filed stricter than the source, its floor alone is recorded with one event")
    func aFactAlreadyMatchingIsSkipped() async throws {
        let f = try await fixture()
        let ahead = "00000000-0000-4000-8000-00000000f007"
        let restricted = (f.source.adjectiveBitmap & ~(63 << 6)) | (Int64(AdjectiveSensitivity.restricted.rawValue) << 6)
        // Already restricted, with a high bit the source does not carry.
        try await f.estate.store.addKGFact(KGFact(id: ahead, subject: "s", predicate: "p", object: "o",
            sourceDrawerID: f.source.id, adjectiveBitmap: (restricted & ~63) | (1 << 40), filedAt: filedAt))
        let before = try await row(f.storage, "kg_facts", ahead)
        try await f.estate.mutate(rowID: f.source.id, kind: .correctSensitivity(.restricted), now: filedAt)
        let after = try await row(f.storage, "kg_facts", ahead)
        #expect(bits(after, "adjectiveBitmap") == bits(before, "adjectiveBitmap"), "access and bits 24-63 kept")
        // It was filed restricted under a normal source: the floor is recorded
        // now, read against the source before the write, so the relaxation
        // that may follow still stops at restricted.
        #expect(KGFact.accessFloor(operational: bits(after, "operationalBitmap")) == with(0, sensitivity: 32, exportability: 32, trust: 0))
        let regrade = try await regradeEvents(f.estate, ahead)
        #expect(regrade.count == 1 && regrade.first?.reason == FactSourceRegrade.floorRecordedReason(f.source.id))
        #expect(try await regradeEvents(f.estate, Self.active).count == 1)

    }

    @Test("a fact a peer filed before it saw this device's re-grade arrives under the held source's access, with no event")
    func aLateFactArrivesUnderTheHeldSourcesAccess() async throws {
        let f = try await fixture()
        // The peer's fact, filed under the source's old (normal) access.
        var late = try await record(f.storage, "kg_facts", Self.active)
        let late_id = "00000000-0000-4000-8000-00000000f008"
        late["id"] = .text(late_id)
        try await f.estate.mutate(rowID: f.source.id, kind: .correctSensitivity(.elevated), now: filedAt)
        let source = try await row(f.storage, "drawers", f.source.id)
        _ = try await SensitivityFilteredStorage(wrapping: f.storage, now: TestInstant.clock).rowStore.insertSync(table: "kg_facts", values: late)
        let arrived = try await row(f.storage, "kg_facts", late_id)
        #expect(bits(arrived, "adjectiveBitmap") & FactSourceRegrade.accessMask == bits(source, "adjectiveBitmap") & FactSourceRegrade.accessMask)
        #expect(bits(arrived, "adjectiveBitmap") & ~FactSourceRegrade.accessMask == bits(StorageRow(values: late), "adjectiveBitmap") & ~FactSourceRegrade.accessMask)
        #expect(try await events(f.estate, late_id).isEmpty)
    }

    @Test("facts that arrive before their drawer are re-graded when the drawer arrives, on both write paths")
    func factsBeforeTheirDrawerAreRegradedWhenItArrives() async throws {
        for path in ["upsertSync", "transaction"] {
            let a = try await fixture()
            var facts: [[String: TypedValue]] = []
            for id in Self.regraded { facts.append(try await record(a.storage, "kg_facts", id)) }
            try await a.estate.mutate(rowID: a.source.id, kind: .correctSensitivity(.elevated), now: filedAt)
            let drawer = try await record(a.storage, "drawers", a.source.id)
            let elevated = bits(StorageRow(values: drawer), "adjectiveBitmap")
            // Device B holds the estate's other rows but not this drawer yet.
            let url = TestStorage.tempURL()
            let storageB = TestStorage.sqlite(url)
            let b = try await Estate.create(storage: storageB, owner: OwnerCredentials(ownerIdentifier: "test-owner"),
                now: filedAt)
            let seam = SensitivityFilteredStorage(wrapping: storageB, now: TestInstant.clock)
            for fact in facts { _ = try await seam.rowStore.insertSync(table: "kg_facts", values: fact) }
            if path == "upsertSync" {
                _ = try await seam.rowStore.upsertSync(table: "drawers", values: drawer, conflictColumns: ["id"])
            } else {
                try await seam.transaction(isolation: .serializable) { txn in
                    _ = try await txn.rowStore.upsertSync(table: "drawers", values: drawer, conflictColumns: ["id"])
                }
            }
            for id in Self.regraded {
                let fact = try await row(storageB, "kg_facts", id)
                #expect(bits(fact, "adjectiveBitmap") & FactSourceRegrade.accessMask == elevated & FactSourceRegrade.accessMask, "\(path) \(id)")
                let regrade = try await regradeEvents(b, id)
                #expect(regrade.count == 1 && regrade.first?.actor == FactSourceRegrade.inboundActor, "\(path) \(id)")
            }
        }
    }

    @Test("a peer drawer the re-grade refuses (secret and exportable) leaves nothing written, on both write paths")
    func aRefusedPeerRegradeWritesNothing() async throws {
        for path in ["upsertSync", "transaction"] {
            let f = try await fixture()
            // The source made public: its facts follow it (no field floored), so
            // a secret and public source would file them secret and public.
            try await f.estate.mutate(rowID: f.source.id, kind: .correctExportability(.public_), now: filedAt)
            let open = "00000000-0000-4000-8000-00000000f011"
            try await file(f, open, adjective: bits(try await row(f.storage, "drawers", f.source.id), "adjectiveBitmap") & ~63)
            var before: [String: StorageRow] = [:]
            var priorEvents: [String: Int] = [:]
            for id in Self.regraded + [open] {
                before[id] = try await row(f.storage, "kg_facts", id)
                priorEvents[id] = try await regradeEvents(f.estate, id).count
            }
            let drawerBefore = try await row(f.storage, "drawers", f.source.id)
            var record = try await record(f.storage, "drawers", f.source.id)
            // Secret (48) and public (32): I-22, which a fact may not carry.
            var adjective = bits(drawerBefore, "adjectiveBitmap")
            adjective = (adjective & ~(63 << 6)) | (48 << 6)
            adjective = (adjective & ~(63 << 12)) | (32 << 12)
            record["adjectiveBitmap"] = .bitmap(adjective)
            let sent = record
            let seam = SensitivityFilteredStorage(wrapping: f.storage, ceiling: .secret, now: TestInstant.clock)
            await #expect(throws: (any Error).self) {
                if path == "upsertSync" {
                    _ = try await seam.rowStore.upsertSync(table: "drawers", values: sent, conflictColumns: ["id"])
                } else {
                    try await seam.transaction(isolation: .serializable) { txn in
                        _ = try await txn.rowStore.upsertSync(table: "drawers", values: sent, conflictColumns: ["id"])
                    }
                }
            }
            #expect(try await row(f.storage, "drawers", f.source.id).values == drawerBefore.values, "\(path): the drawer is not written")
            for id in Self.regraded + [open] {
                #expect(try await row(f.storage, "kg_facts", id).values == before[id]!.values, "\(path) \(id)")
                #expect(try await regradeEvents(f.estate, id).count == priorEvents[id]!, "\(path) \(id): no event")
            }
        }
    }
}
