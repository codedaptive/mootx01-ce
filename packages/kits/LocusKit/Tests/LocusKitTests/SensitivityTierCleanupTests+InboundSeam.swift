// SensitivityTierCleanupTests+InboundSeam.swift
//
// The inbound seam (tunnels; trust on every table), part of SensitivityTierCleanupTests.

import Foundation
import Testing
import PersistenceKit
import SubstrateTypes
@testable import LocusKit

extension SensitivityTierCleanupTests {

    // MARK: - The inbound seam (tunnels; trust on every table)

    @Test("an inbound tunnel with a sensitivity between the tiers, an undeclared trust, or secret with public is refused, naming no value, and nothing is written; a tier tunnel is admitted")
    func anInboundTunnelWithUndeclaredAccessIsRefused() async throws {
        let f = try await fixture()
        try await f.estate.store.addTunnel(Tunnel(id: "tier-tunnel", sourceWing: "w", sourceRoom: "r",
            targetWing: "w", targetRoom: "r2", label: "references", addedBy: "test-agent",
            filedAt: Date(timeIntervalSince1970: 1_790_000_000)))
        let held = try await record(f.storage, "tunnels", "tier-tunnel")
        let seam = InboundSyncStorage(wrapping: f.storage, now: TestInstant.clock)
        for (adjective, field) in [(Int64(8) << 6, "sensitivity"), (17 << 6, "sensitivity"), (50 << 6, "sensitivity"),
                                   (9 << 18, "trust"), (48 << 6 | 32 << 12, "I-22")] {
            for id in ["tier-tunnel", "new-tier-tunnel"] {
                var sent = held
                sent["id"] = .text(id)
                sent["adjectiveBitmap"] = .bitmap(adjective)
                let row = sent
                for path in ["insertSync", "upsertSync", "transaction"] where !(path == "insertSync" && id == "tier-tunnel") {
                    let before = try await f.storage.rowStore.query(table: "tunnels", where: nil, orderBy: [],
                                                                    limit: nil, offset: nil).map(\.values)
                    do {
                        switch path {
                        case "insertSync": _ = try await seam.rowStore.insertSync(table: "tunnels", values: row)
                        case "upsertSync":
                            _ = try await seam.rowStore.upsertSync(table: "tunnels", values: row, conflictColumns: ["id"])
                        default:
                            try await seam.transaction(isolation: .serializable) { txn in
                                _ = try await txn.rowStore.upsertSync(table: "tunnels", values: row, conflictColumns: ["id"])
                            }
                        }
                        Issue.record("\(adjective) \(id) \(path): admitted")
                    } catch StorageError.constraintViolation(let detail) {
                        #expect(detail.contains("adjectiveBitmap") && detail.contains(field), "names the field")
                        #expect(!detail.contains("\(adjective)"), "names no value")
                    }
                    let after = try await f.storage.rowStore.query(table: "tunnels", where: nil, orderBy: [],
                                                                   limit: nil, offset: nil).map(\.values)
                    #expect(after == before, "\(adjective) \(id) \(path): nothing written")
                }
            }
        }
        // A tier value is admitted; a letter-case variant of the column is not.
        var admitted = held
        admitted["adjectiveBitmap"] = .bitmap(32 << 6)
        _ = try await seam.rowStore.upsertSync(table: "tunnels", values: admitted, conflictColumns: ["id"])
        #expect(bits(try await record(f.storage, "tunnels", "tier-tunnel")) == 32 << 6)
        var variant = held
        variant["adjectiveBitmap"] = nil
        variant["AdjectiveBitmap"] = .bitmap(8 << 6)
        let sentVariant = variant
        await #expect(throws: StorageError.self) {
            _ = try await seam.rowStore.upsertSync(table: "tunnels", values: sentVariant, conflictColumns: ["id"])
        }
        #expect(bits(try await record(f.storage, "tunnels", "tier-tunnel")) == 32 << 6)
    }

    @Test("an inbound drawer or fact with a trust raw above 6 is refused, naming no value, and nothing is written")
    func anInboundUndeclaredTrustIsRefused() async throws {
        let f = try await fixture()
        let factID = "00000000-0000-4000-8000-0000000fd001"
        try await f.estate.store.addKGFact(fact(factID, f.source, adjective: 0))
        let seam = InboundSyncStorage(wrapping: f.storage, now: TestInstant.clock)
        for (table, id) in [("drawers", f.source.id), ("kg_facts", factID)] {
            let held = try await record(f.storage, table, id)
            var sent = held
            sent["adjectiveBitmap"] = .bitmap((bits(held) & ~(63 << 18)) | 9 << 18)
            let row = sent
            do {
                _ = try await seam.rowStore.upsertSync(table: table, values: row, conflictColumns: ["id"])
                Issue.record("\(table): admitted")
            } catch StorageError.constraintViolation(let detail) {
                #expect(detail.contains("adjectiveBitmap") && detail.contains("trust"), "\(table): names the field")
            }
            #expect(try await record(f.storage, table, id) == held, "\(table): nothing written")
        }
    }
}
