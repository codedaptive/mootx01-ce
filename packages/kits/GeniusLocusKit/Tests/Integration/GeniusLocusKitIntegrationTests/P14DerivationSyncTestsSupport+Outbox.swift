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

// P14DerivationSyncTests support: outbox keys, the waits on A's outbox, and the artifact snapshot a pass
// is measured against.

extension P14DerivationSyncTests {
    /// An outbox entry's identity as the outbox records it: the table it syncs
    /// under and the row key derived from the row's primary key.
    struct OutboxKey: Hashable {
        let table: String
        let rowKey: String
    }

    /// The primary-key column whose text the outbox row key derives from.
    /// `kg_fact_canonical_values` is keyed by `fact_id`; the other tables this
    /// suite syncs are keyed by `id`.
    static func primaryKeyColumn(_ table: String) -> String {
        table == "kg_fact_canonical_values" ? "fact_id" : "id"
    }

    /// The outbox identity of a row, given the text of its primary key.
    static func outboxKey(table: String, primaryKey: String) -> OutboxKey {
        OutboxKey(table: table, rowKey: RowKeyDerivation.deterministicRowKey(from: primaryKey).uuidString)
    }

    /// The outbox identity of `row`, or nil when the row has no text primary key.
    static func outboxKey(table: String, row: StorageRow) -> OutboxKey? {
        guard case let .text(primaryKey)? = row[primaryKeyColumn(table)] else { return nil }
        return outboxKey(table: table, primaryKey: primaryKey)
    }

    /// Waits until A's outbox holds a write (insert or update) entry for every key
    /// in `keys` whose id is not in `before`. Each surviving outbox append mints a
    /// fresh id, so an entry already queued for the same row cannot stand in for
    /// the write under test. Every caller waits for a write it made, so a delete
    /// entry never counts. It wakes on A's outbox changes and, in the gated
    /// fixture, on each parked notification. While keys are missing it prints
    /// them (`awaitOutbox: still missing ...`); a key that never arrives leaves
    /// the test waiting, and the runner ends the hung run with that line naming
    /// the missing keys.
    func awaitOwnEntries(_ p: Pair, keys: Set<OutboxKey>, notIn before: Set<UUID>) async throws {
        try await awaitOutbox(p.sa, wakingAlsoOn: await p.observerGate?.parkedSignals()) { entries in
            // A retraction scan can read a result row as a parent and then check its
            // parts and bindings while send() has that row deleted (its delete and
            // re-insert): with no result row they resolve no source, so the scan
            // queues a delete for their keys. A later send() of those rows can find
            // that delete after its own `before`; only a write entry stands for the
            // write under test, so the delete never satisfies the wait.
            let missing = keys.filter { key in
                !entries.contains { $0.tableName == key.table && $0.rowKey == key.rowKey
                    && $0.event != .delete && !before.contains($0.id) }
            }
            guard !missing.isEmpty else { return nil }
            // In the gated fixture, a result must reach the outbox before any
            // of this pass's held artifact notifications may proceed.
            if !missing.contains(where: { $0.table == "derivation_results" }) {
                await p.observerGate?.releasePending()
            }
            return missing.map { "A's outbox entry for \($0.table)/\($0.rowKey.prefix(8))" }.sorted()
                .joined(separator: ", ")
        }
    }

    /// Pushes A's outbox. A push that ships nothing records an issue that names
    /// what the outbox still holds, so a failure states the route it took.
    func pushOwnEntries(_ p: Pair, label: String) async throws {
        let pushed = try await p.transport.engineA.push().pushed
        guard pushed == 0 else { return }
        let residue = try await OutboxStore.readBatch(from: p.sa, limit: Int.max)
            .map { "\($0.tableName)/\($0.event.rawValue)/\($0.rowKey.prefix(8))" }
        Issue.record("\(label): push shipped nothing; A's outbox holds [\(residue.joined(separator: ", "))]")
    }

    /// A producer's outbox ids and artifact rows at one moment: the baseline a
    /// later write is measured against.
    struct ArtifactSnapshot {
        let outboxIDs: Set<UUID>
        let rows: [OutboxKey: StorageRow]
    }

    func artifactSnapshot(_ p: Pair) async throws -> ArtifactSnapshot {
        let outboxIDs = Set(try await OutboxStore.readBatch(from: p.sa, limit: Int.max).map(\.id))
        var keyed: [OutboxKey: StorageRow] = [:]
        for table in Self.artifactTables {
            for row in try await rows(p.sa, table) {
                if let key = Self.outboxKey(table: table, row: row) { keyed[key] = row }
            }
        }
        return ArtifactSnapshot(outboxIDs: outboxIDs, rows: keyed)
    }

    /// The outbox keys a pass must have queued on A: every artifact row it created,
    /// or whose sync-meaningful values it changed. Excluded-only updates queue nothing.
    func changedArtifactKeys(_ p: Pair, since before: ArtifactSnapshot) async throws -> Set<OutboxKey> {
        var expected: Set<OutboxKey> = []
        let syncManifest = manifest()
        for table in Self.artifactTables {
            let excluded = syncManifest.table(named: table)?.excludedColumns ?? []
            for row in try await rows(p.sa, table) {
                guard let key = Self.outboxKey(table: table, row: row) else {
                    Issue.record("a row in \(table) has no text primary key, so its outbox entry cannot be awaited")
                    continue
                }
                // Match the observer's projection: a local quality_rank update
                // is storm-killed and cannot supply a fresh outbox entry.
                let previous = before.rows[key].map { Projection.outboundStrip(values: $0.values, excluded: excluded) }
                let current = Projection.outboundStrip(values: row.values, excluded: excluded)
                if previous != current { expected.insert(key) }
            }
        }
        return expected
    }

    /// Waits until A's outbox holds every sync-meaningful artifact write the pass
    /// made across all five artifact tables. Each table's observer runs separately,
    /// so results, parts, facts, bindings and canonical values must all be ready.
    func awaitArtifactPass(_ p: Pair, since before: ArtifactSnapshot) async throws {
        let keys = try await changedArtifactKeys(p, since: before)
        try await awaitOwnEntries(p, keys: keys, notIn: before.outboxIDs)
    }
}
