import Foundation
import PersistenceKit
@testable import SubstrateLib
import SubstrateTypes
import Testing
@testable import LocusKit

extension FactSourceRegradeTests {
    @Test("a peer's exportability-only change re-grades this device's copies of the facts, on both write paths; a peer making the source public makes this device's locally filed facts public")
    func peerExportabilityOnlyChangeRegradesAtTheSeam() async throws {
        for path in ["upsertSync", "transaction"] {
            let f = try await fixture()
            let seam = InboundSyncStorage(wrapping: f.storage, now: TestInstant.clock)
            func deliver(exportability: Int64) async throws {
                var record = try await record(f.storage, "drawers", f.source.id)
                // Exportability is bits 12-17; public is raw 32 (cookbook §2.3).
                record["adjectiveBitmap"] = .bitmap((bits(StorageRow(values: record), "adjectiveBitmap") & ~(63 << 12))
                    | (exportability << 12))
                let sent = record
                if path == "upsertSync" {
                    _ = try await seam.rowStore.upsertSync(table: "drawers", values: sent, conflictColumns: ["id"])
                } else {
                    try await seam.transaction(isolation: .serializable) { txn in
                        _ = try await txn.rowStore.upsertSync(table: "drawers", values: sent, conflictColumns: ["id"])
                    }
                }
            }
            var before: [String: StorageRow] = [:]
            for id in Self.regraded + Self.untouched { before[id] = try await row(f.storage, "kg_facts", id) }
            try await deliver(exportability: 32)
            for id in Self.regraded {
                #expect(FactSourceRegrade.isPublic(bits(try await row(f.storage, "kg_facts", id), "adjectiveBitmap")),
                        "\(path) \(id): filed under the source's own access, public as its source")
                #expect(try await regradeEvents(f.estate, id).count == 1, "\(path) \(id): one event")
            }
            for id in Self.untouched {
                #expect(try await row(f.storage, "kg_facts", id).values == before[id]!.values, "\(path) \(id): untouched")
                #expect(try await regradeEvents(f.estate, id).isEmpty, "\(path) \(id): no event")
            }
            let open = "00000000-0000-4000-8000-00000000f011"
            try await file(f, open, adjective: bits(try await row(f.storage, "drawers", f.source.id), "adjectiveBitmap") & ~63)
            try await deliver(exportability: 0)
            #expect(!FactSourceRegrade.isPublic(bits(try await row(f.storage, "kg_facts", open), "adjectiveBitmap")),
                    "\(path): private as the source")
            let regrade = try await regradeEvents(f.estate, open)
            #expect(regrade.count == 1 && regrade.first?.actor == FactSourceRegrade.inboundActor, "\(path)")
            for id in Self.untouched {
                #expect(try await regradeEvents(f.estate, id).isEmpty, "\(path) \(id): untouched")
            }
        }
    }

    @Test("a re-grade synced from a peer is applied here as the same change, with this device's events, on both write paths")
    func peerRegradeAppliedAtTheSeam() async throws {
        for path in ["upsertSync", "transaction"] {
            let f = try await fixture()
            var before: [String: StorageRow] = [:]
            for id in Self.regraded + Self.untouched { before[id] = try await row(f.storage, "kg_facts", id) }
            // The peer raised the source to elevated and its trust to derived;
            // its record is the stored row with the new adjective bitmap.
            var record = try await row(f.storage, "drawers", f.source.id).values
            for key in record.keys where key.hasPrefix("g_") { record[key] = nil }
            var adjective = bits(StorageRow(values: record), "adjectiveBitmap")
            // Sensitivity is bits 6-11 and trust bits 18-23 (cookbook §2.3).
            adjective = (adjective & ~(63 << 6)) | (Int64(AdjectiveSensitivity.elevated.rawValue) << 6)
            adjective = (adjective & ~(63 << 18)) | (Int64(Trust.derived.rawValue) << 18)
            record["adjectiveBitmap"] = .bitmap(adjective)
            let sent = record
            let seam = SensitivityFilteredStorage(wrapping: f.storage, now: TestInstant.clock)
            func deliver() async throws {
                if path == "upsertSync" {
                    _ = try await seam.rowStore.upsertSync(table: "drawers", values: sent, conflictColumns: ["id"])
                } else {
                    try await seam.transaction(isolation: .serializable) { txn in
                        _ = try await txn.rowStore.upsertSync(table: "drawers", values: sent, conflictColumns: ["id"])
                    }
                }
            }
            try await deliver()
            for id in Self.regraded {
                let fact = try await row(f.storage, "kg_facts", id)
                #expect(bits(fact, "adjectiveBitmap") == (bits(before[id]!, "adjectiveBitmap") & ~FactSourceRegrade.accessMask) | (adjective & FactSourceRegrade.accessMask),
                        "\(path) \(id): the access fields follow the synced source")
                #expect(bits(fact, "operationalBitmap") & ~KGFact.accessFloorMask == bits(before[id]!, "operationalBitmap"))
                let regrade = try await regradeEvents(f.estate, id)
                #expect(regrade.count == 1, "\(path) \(id): this device records its own event")
                #expect(regrade.first?.actor == FactSourceRegrade.inboundActor)
            }
            for id in Self.untouched {
                #expect(try await row(f.storage, "kg_facts", id).values == before[id]!.values, "\(path) \(id): unchanged")
            }
            // The same record again changes nothing and records nothing.
            try await deliver()
            for id in Self.regraded { #expect(try await regradeEvents(f.estate, id).count == 1, "\(path) \(id): no second event") }
        }
    }
}
