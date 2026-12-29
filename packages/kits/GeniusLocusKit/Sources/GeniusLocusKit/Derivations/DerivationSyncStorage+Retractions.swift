import Foundation
import PersistenceKit

extension DerivationSyncStorage {
    /// Source-indexed, paged retractions. Grant owners can call this after a
    /// permission change without scanning unrelated estate content. A cancelled
    /// scan throws `CancellationError`, so a scan cut short never returns as complete.
    public func retractions(table: String, sourceID: String,
                            emit: @Sendable (TableChange) -> Void) async throws {
        guard Self.derivedTables.contains(table) else { return }
        if table == "derivation_result_parts" || table == "fact_derivation_bindings" || table == "kg_fact_canonical_values" {
            let canonical = table == "kg_fact_canonical_values"
            let parents = canonical ? "kg_facts" : "derivation_results"
            let sourceColumn = canonical ? "sourceDrawerID" : "source_id"
            try await scan(table: parents, predicate: .eq(Column(table: parents, name: sourceColumn), .text(sourceID))) { parent in
                guard let id = Self.text(parent.values, "id") else { return }
                let column = canonical ? "fact_id" : "result_id"
                try await self.retractRows(table: table,
                    predicate: .eq(Column(table: table, name: column), .text(id)), emit: emit)
            }
        } else {
            let sourceColumn = table == "kg_facts" ? "sourceDrawerID" : "source_id"
            try await retractRows(table: table,
                predicate: .eq(Column(table: table, name: sourceColumn), .text(sourceID)), emit: emit)
        }
    }
    private func retractRows(table: String, predicate: StoragePredicate,
                             emit: @Sendable (TableChange) -> Void) async throws {
        let key = table == "kg_fact_canonical_values" ? "fact_id" : "id"
        try await scan(table: table, predicate: predicate) { row in
            if !(try await self.permitsOutbound(table: table, values: row.values)),
               let id = Self.text(row.values, key), let uuid = UUID(uuidString: id) {
                emit(TableChange(table: table, event: .delete, rowKey: uuid, values: nil))
            }
        }
    }
    private func scan(table: String, predicate: StoragePredicate,
                      visit: @Sendable (StorageRow) async throws -> Void) async throws {
        let key = table == "kg_fact_canonical_values" ? "fact_id" : "id"
        var after: String?
        while true {
            try Task.checkCancellation()
            let pagePredicate = after.map { StoragePredicate.and([predicate,
                .gt(Column(table: table, name: key), .text($0))]) } ?? predicate
            let rows = try await base.rowStore.query(table: table, where: pagePredicate,
                orderBy: [OrderClause(column: Column(table: table, name: key), direction: .ascending)],
                limit: 128, offset: nil)
            for row in rows { try await visit(row) }
            guard rows.count == 128, let last = rows.last,
                  let next = Self.text(last.values, key), next != after else { return }
            after = next
        }
    }
}
