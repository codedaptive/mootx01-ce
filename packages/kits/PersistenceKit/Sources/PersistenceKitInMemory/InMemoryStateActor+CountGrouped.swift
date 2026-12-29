import Foundation
import PersistenceKit
import SubstrateTypes

extension InMemoryStateActor {
    func countGroupedRows(
        table: String, groupBy: GroupKey, where predicate: StoragePredicate?
    ) throws -> [RowGroupCount] {
        let t = state.tables[table]
        try validateGroupColumn(table: table, groupBy: groupBy, declaration: t?.declaration)
        try validateTextPredicate(table: table, predicate: predicate)
        let column = groupBy.column
        let fold: (String) -> String
        switch groupBy {
        case .column: fold = { $0 }
        case .asciiLowercased: fold = asciiLowercased
        }
        var counts: [[UInt8]?: Int] = [:]
        if let t {
            forEachMatchingRow(in: t, where: predicate) { _, row in
                guard case .text(let text) = row[column] else {
                    counts[[UInt8]?.none, default: 0] += 1
                    return
                }
                counts[Array(fold(text).utf8), default: 0] += 1
            }
        }
        return counts
            .sorted { lhs, rhs in
                guard let right = rhs.key else { return false }
                guard let left = lhs.key else { return true }
                return left.lexicographicallyPrecedes(right)
            }
            .map { RowGroupCount(key: $0.key.map { String(decoding: $0, as: UTF8.self) }, count: $0.value) }
    }
}
