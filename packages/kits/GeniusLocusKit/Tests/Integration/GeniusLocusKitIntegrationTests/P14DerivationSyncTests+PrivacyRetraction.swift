import CloudKit
import ConvergenceKit
import ConvergenceKitCloudKit
import FactExtractionKit
import Foundation
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
import LatticeLib
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import ConvergenceKitCloudKit
@testable import ConvergenceKitCloudKitTestSupport
@_spi(Testing) @testable import GeniusLocusKit

// P14DerivationSyncTests: CloudKit privacy tombstones remove a peer's artifacts and keep the sender's copies.

extension P14DerivationSyncTests {
    @Test("CloudKit privacy tombstones remove all peer artifacts and preserve the sender's restricted copies")
    func cloudKitAppliedPrivacyRetraction() async throws {
        let p = try await pair(); try await sendAll(p)
        let cloudRows = await p.transport.cloud.allDataRecords()
        #expect(Set(cloudRows.map(\.recordID)).count == cloudRows.count)
        #expect(cloudRows.contains { $0.recordType.hasSuffix("_kg_facts") })
        #expect(cloudRows.contains { $0.recordType.hasSuffix("_fact_derivation_bindings") })
        #expect(cloudRows.contains { $0.recordType.hasSuffix("_kg_fact_canonical_values") })
        #expect(try await p.b.acceptTransferredDerivation(p.bh, resultID: p.result.resultID,
            policies: p.policies, now: now) == .accepted)
        for table in Self.artifactTables { #expect(!(try await rows(p.sb, table)).isEmpty) }
        var changed = try #require(p.rows["drawers"]?.first { $0["id"] == .text(p.source.id) }).values
        let bitmap: Int64
        switch changed["adjectiveBitmap"] {
        case let .bitmap(value)?, let .int(value)?: bitmap = value
        default: throw P14FailedHook.Failure.interrupted
        }
        changed["adjectiveBitmap"] = .bitmap((bitmap & ~(Int64(63) << 6)) | (Int64(32) << 6))
        try await p.transport.writeLocal(to: p.transport.engineA, storage: p.sa, table: "drawers", row: changed)
        let expected = Set(Self.artifactTables + ["drawers"])
        // Wait for one retraction per row, not one per table: a family can hold
        // two rows (derivation_results), and each needs its own retraction
        // queued in A's outbox before the push.
        var expectedRows: [String: Int] = ["drawers": 1]
        for table in Self.artifactTables { expectedRows[table] = p.rows[table]?.count ?? 0 }
        func complete(_ entries: [OutboxEntry]) -> Bool {
            expectedRows.allSatisfy { table, count in entries.filter { $0.tableName == table }.count >= count }
        }
        try await awaitOutbox(p.sa) { entries in
            let short = expectedRows.compactMap { table, need -> String? in
                let have = entries.filter { $0.tableName == table }.count
                return have < need ? "\(table): \(have)/\(need)" : nil
            }
            return short.isEmpty ? nil : "A's outbox retractions for " + short.sorted().joined(separator: ", ")
        }
        let queued = try await OutboxStore.readBatch(from: p.sa, limit: Int.max)
        #expect(complete(queued))
        for entry in queued where expected.contains(entry.tableName) {
            #expect(entry.event == .delete)
            #expect(entry.valuesData == nil, "retractions carry neither payload nor source metadata")
        }
        #expect(try await p.transport.engineA.push().pushed >= expected.count)
        _ = try await p.transport.engineB.pull()
        for table in Self.artifactTables { #expect(try await rows(p.sb, table).isEmpty) }
        #expect(try await visible(p).isEmpty)
        // Own-zone replay must not delete the authoritative restricted source/results.
        _ = try await p.transport.engineA.pull()
        for table in Self.artifactTables {
            #expect(try await rows(p.sa, table).count == p.rows[table]?.count)
        }
        let retainedSource = try await rows(p.sa, "drawers").first { $0["id"] == .text(p.source.id) }
        #expect(retainedSource?["adjectiveBitmap"] == changed["adjectiveBitmap"])
        // B queues nothing after applying the retractions; on failure, names each entry B holds.
        let residueB = try await OutboxStore.readBatch(from: p.sb, limit: Int.max)
            .map { "\($0.tableName)/\($0.event.rawValue)/\($0.rowKey)" }
        #expect(residueB.isEmpty, "B's outbox held [\(residueB.joined(separator: ", "))]")
    }
}
