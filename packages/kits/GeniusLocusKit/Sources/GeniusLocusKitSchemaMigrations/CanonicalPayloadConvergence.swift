import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit

/// Converges `kg_fact_canonical_values.canonical_payload` to the one shared
/// format: `JSONEncoder` bytes of `KGFactCanonicalValue` (sorted
/// keys, unescaped slashes), pinned by the shared vector
/// `LocusKit/Tests/Conformance/canonical_payload_v1.json`. Rust estates written
/// before that format hold rows in the earlier Rust encoding: snake_case keys,
/// the assertion kind as a camelCase name (`"asserted"`), absent optionals as
/// `null`. Product readers refuse such a row with
/// `FactQueryError.canonicalPayloadNeedsUpgrade`; this pass is the one place
/// that reads it.
///
/// Every row is paged in fact-id order. A row that decodes as the shared format
/// is counted current and left alone. A Rust-format row that
/// `FactCanonicalValueStore.earlierRustPayloadValue` converts, and whose
/// identity columns match the converted value
/// (`FactCanonicalValueStore.identityColumnsMatch`), is written back through
/// `FactCanonicalValueStore.insert`: the payload changes, every column keeps
/// its value. Every other row is left unchanged and counted unreadable. That
/// is the same rule readers apply: they raise the upgrade error only for the
/// rows this pass rewrites and skip the rest, so after a pass no row makes a
/// reader throw. A second pass rewrites nothing.
///
/// `kg_fact_canonical_values` syncs append-only, so a rewrite does not reach
/// peers; each device converts its own rows on its own upgrade.
///
/// Not a format capsule: a peer still on an earlier build can sync a
/// Rust-format row in after this device converged, so `mootx01 upgrade` runs
/// the pass on every invocation before template-fact re-projection (which
/// decodes the payload and skips a row it cannot read), with only the model
/// package install, which opens no estate, between them.
public enum CanonicalPayloadConvergence {
    /// Rows read per page, in fact-id order.
    static let pageSize = 256

    package static func run(storage: any Storage) async throws -> CanonicalPayloadConvergenceReport {
        var report = CanonicalPayloadConvergenceReport()
        guard try await storage.currentSchemaVersion(for: FactCanonicalValueStore.schemaDeclaration.kitID) > 0 else {
            return report
        }
        let table = "kg_fact_canonical_values"
        // Offset paging over a fixed order: a rewrite never changes a row's
        // fact id, and every row, whatever its id, moves the page forward.
        var offset = 0
        while true {
            let page = try await storage.rowStore.query(table: table, where: nil,
                orderBy: [OrderClause(column: Column(table: table, name: "fact_id"), direction: .ascending)],
                limit: pageSize, offset: offset)
            offset += page.count
            for row in page {
                report.examined += 1
                guard case .text(let factID)? = row["fact_id"] else { report.unreadable += 1; continue }
                switch converted(row: row) {
                case .current: report.current += 1
                case .unreadable: report.unreadable += 1
                case .rewrite(let value):
                    try await FactCanonicalValueStore.insert(value, factID: factID, rowStore: storage.rowStore)
                    report.rewritten += 1
                }
            }
            if page.count < pageSize { break }
        }
        return report
    }

    private enum Row { case current, unreadable, rewrite(KGFactCanonicalValue) }

    private static func converted(row: StorageRow) -> Row {
        // SQLite reports JSON's physical BLOB storage on a reopened estate.
        let bytes: Data
        switch row["canonical_payload"] {
        case .json(let value)?, .blob(let value)?: bytes = value
        default: return .unreadable
        }
        if FactCanonicalValueStore.decodePayload(bytes) != nil { return .current }
        guard let value = FactCanonicalValueStore.earlierRustPayloadValue(bytes),
              FactCanonicalValueStore.identityColumnsMatch(row, value) else { return .unreadable }
        return .rewrite(value)
    }
}
