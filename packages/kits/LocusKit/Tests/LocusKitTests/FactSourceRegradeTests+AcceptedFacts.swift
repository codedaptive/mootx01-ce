import Foundation
import PersistenceKit
@testable import SubstrateLib
import SubstrateTypes
import Testing
@testable import LocusKit

extension FactSourceRegradeTests {
    @Test("a relaxing re-grade leaves accepted facts accepted with their access unchanged, including a trust raw that falls below canonical (S-1)")
    func relaxationLeavesAcceptedFacts() async throws {
        let f = try await fixture()
        try await f.estate.mutate(rowID: f.source.id, kind: .correctTrust(.canonical), now: filedAt)
        try await f.estate.mutate(rowID: f.source.id, kind: .correctSensitivity(.elevated), now: filedAt)
        _ = try await addAccepted(f, Self.acceptedID)
        let before = try await row(f.storage, "kg_facts", Self.acceptedID)
        try await f.estate.mutate(rowID: f.source.id, kind: .correctSensitivity(.normal), now: filedAt)
        try await f.estate.mutate(rowID: f.source.id, kind: .correctExportability(.public_), now: filedAt)
        // Trust raw 3 -> 1 is more trusted: a relaxation. Copying it onto the
        // accepted fact would break S-1; it is never copied and never refused.
        try await f.estate.mutate(rowID: f.source.id, kind: .correctTrust(.observed), now: filedAt)
        let source = try await row(f.storage, "drawers", f.source.id)
        #expect(bits(source, "adjectiveBitmap") >> 18 & 63 == Int64(Trust.observed.rawValue), "the relaxations committed")
        #expect(try await row(f.storage, "kg_facts", Self.acceptedID).values == before.values)
        #expect(try await events(f.estate, Self.acceptedID).isEmpty)
    }

    @Test("a peer's tightening contests this device's accepted copies on both write paths, actor inbound-sync; a mixed change takes the stricter of each field")
    func peerTighteningDemotesAcceptedCopies() async throws {
        for path in ["upsertSync", "transaction"] {
            let f = try await fixture()
            try await f.estate.mutate(rowID: f.source.id, kind: .correctTrust(.canonical), now: filedAt)
            let prior = try await addAccepted(f, Self.acceptedID)
            // The peer's row: sensitivity up (tightens), trust raw 3 -> 1 (relaxes).
            var record = try await record(f.storage, "drawers", f.source.id)
            var adjective = bits(StorageRow(values: record), "adjectiveBitmap")
            adjective = (adjective & ~(63 << 6)) | (Int64(AdjectiveSensitivity.elevated.rawValue) << 6)
            adjective = (adjective & ~(63 << 18)) | (Int64(Trust.observed.rawValue) << 18)
            record["adjectiveBitmap"] = .bitmap(adjective)
            let sent = record
            let seam = SensitivityFilteredStorage(wrapping: f.storage, now: TestInstant.clock)
            if path == "upsertSync" {
                _ = try await seam.rowStore.upsertSync(table: "drawers", values: sent, conflictColumns: ["id"])
            } else {
                try await seam.transaction(isolation: .serializable) { txn in
                    _ = try await txn.rowStore.upsertSync(table: "drawers", values: sent, conflictColumns: ["id"])
                }
            }
            let fact = bits(try await row(f.storage, "kg_facts", Self.acceptedID), "adjectiveBitmap")
            // Sensitivity takes the source's elevated; trust keeps the fact's
            // canonical (raw 3), never the relaxed observed (raw 1).
            #expect(fact == (prior & ~((63 << 6) | 63)) | (Int64(AdjectiveSensitivity.elevated.rawValue) << 6)
                    | Int64(RowState.contested.rawValue), "\(path): contested, the stricter of each field")
            let demotion = try await demotionEvents(f.estate, Self.acceptedID)
            let regrade = try await regradeEvents(f.estate, Self.acceptedID)
            #expect(demotion.count == 1 && demotion.first?.actor == FactSourceRegrade.inboundActor, "\(path)")
            #expect(regrade.count == 1 && regrade.first?.actor == FactSourceRegrade.inboundActor, "\(path)")
        }
    }

    @Test("a relaxation withheld from an accepted fact is never delivered by a later tightening: locally, from a peer, and by the upgrade backfill")
    func aWithheldRelaxationNeverWidensLater() async throws {
        for path in ["local", "peer", "backfill"] {
            let f = try await fixture()
            try await f.estate.mutate(rowID: f.source.id, kind: .correctTrust(.canonical), now: filedAt)
            let prior = try await addAccepted(f, Self.acceptedID)
            // The source is made public (a relaxation: the accepted fact stays private) ...
            try await f.estate.mutate(rowID: f.source.id, kind: .correctExportability(.public_), now: filedAt)
            #expect(!FactSourceRegrade.isPublic(bits(try await row(f.storage, "kg_facts", Self.acceptedID), "adjectiveBitmap")))
            // ... then its trust falls one step (raw 3 -> 4: a tightening).
            switch path {
            case "local":
                try await f.estate.mutate(rowID: f.source.id, kind: .correctTrust(.derived), now: filedAt)
            case "peer":
                var record = try await record(f.storage, "drawers", f.source.id)
                let adjective = (bits(StorageRow(values: record), "adjectiveBitmap") & ~(63 << 18)) | (Int64(Trust.derived.rawValue) << 18)
                record["adjectiveBitmap"] = .bitmap(adjective)
                _ = try await SensitivityFilteredStorage(wrapping: f.storage, now: TestInstant.clock).rowStore.upsertSync(table: "drawers",
                    values: record, conflictColumns: ["id"])
            default:
                // Behind the re-grade's back, as an older estate holds it.
                let adjective = (bits(try await row(f.storage, "drawers", f.source.id), "adjectiveBitmap") & ~(63 << 18))
                    | (Int64(Trust.derived.rawValue) << 18)
                _ = try await f.storage.rowStore.update(table: "drawers", values: ["adjectiveBitmap": .bitmap(adjective)],
                    where: .eq(Column(table: "drawers", name: "id"), .text(f.source.id)))
                #expect(try await AcceptedFactRegrade.backfill(storage: f.storage, now: Date(timeIntervalSince1970: 1_800_000_000)) == 1)
            }
            let fact = bits(try await row(f.storage, "kg_facts", Self.acceptedID), "adjectiveBitmap")
            #expect(fact & 63 == Int64(RowState.contested.rawValue), "\(path): contested")
            #expect(!FactSourceRegrade.isPublic(fact), "\(path): never made public")
            #expect(fact >> 18 & 63 == Int64(Trust.derived.rawValue), "\(path): the stricter trust")
            #expect(fact >> 6 & 63 == prior >> 6 & 63, "\(path): sensitivity kept")
        }
    }

    @Test("a peer's relaxation leaves this device's accepted copies untouched")
    func peerRelaxationLeavesAcceptedCopies() async throws {
        let f = try await fixture()
        try await f.estate.mutate(rowID: f.source.id, kind: .correctTrust(.canonical), now: filedAt)
        try await f.estate.mutate(rowID: f.source.id, kind: .correctSensitivity(.elevated), now: filedAt)
        _ = try await addAccepted(f, Self.acceptedID)
        let before = try await row(f.storage, "kg_facts", Self.acceptedID)
        var record = try await record(f.storage, "drawers", f.source.id)
        record["adjectiveBitmap"] = .bitmap(bits(StorageRow(values: record), "adjectiveBitmap") & ~(63 << 6))
        _ = try await SensitivityFilteredStorage(wrapping: f.storage, now: TestInstant.clock).rowStore.upsertSync(table: "drawers",
            values: record, conflictColumns: ["id"])
        #expect(try await row(f.storage, "kg_facts", Self.acceptedID).values == before.values)
        #expect(try await events(f.estate, Self.acceptedID).isEmpty)
    }

    @Test("accepted facts that arrive before their drawer are contested when a stricter drawer arrives")
    func acceptedFactsBeforeTheirDrawerAreDemoted() async throws {
        let a = try await fixture()
        try await a.estate.mutate(rowID: a.source.id, kind: .correctTrust(.canonical), now: filedAt)
        _ = try await addAccepted(a, Self.acceptedID)
        let fact = try await record(a.storage, "kg_facts", Self.acceptedID)
        try await a.estate.mutate(rowID: a.source.id, kind: .correctSensitivity(.elevated), now: filedAt)
        let drawer = try await record(a.storage, "drawers", a.source.id)
        let url = TestStorage.tempURL()
        let storageB = TestStorage.sqlite(url)
        let b = try await Estate.create(storage: storageB, owner: OwnerCredentials(ownerIdentifier: "test-owner"),
            now: filedAt)
        let seam = SensitivityFilteredStorage(wrapping: storageB, now: TestInstant.clock)
        _ = try await seam.rowStore.insertSync(table: "kg_facts", values: fact)
        #expect(bits(try await row(storageB, "kg_facts", Self.acceptedID), "adjectiveBitmap") & 63 == Int64(RowState.accepted.rawValue))
        _ = try await seam.rowStore.upsertSync(table: "drawers", values: drawer, conflictColumns: ["id"])
        let stored = bits(try await row(storageB, "kg_facts", Self.acceptedID), "adjectiveBitmap")
        #expect(stored & 63 == Int64(RowState.contested.rawValue))
        #expect(stored >> 6 & 63 == Int64(AdjectiveSensitivity.elevated.rawValue))
        #expect(try await demotionEvents(b, Self.acceptedID).count == 1)
        #expect(try await regradeEvents(b, Self.acceptedID).count == 1)
    }
}
