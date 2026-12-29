import Foundation
import Testing
import GeniusLocusKit
import PersistenceKit

/// The stored rows of a dataset, typed and keyed by their `key` text column.
/// Reads the store directly, so the typed value is observed before any JSON
/// rendering (a nonfinite float renders as null and would hide the type).
package func storedRowsByKey(
    _ kit: GeniusLocusKit, handle: EstateHandle, datasetID: String
) async throws -> [String: [String: TypedValue]] {
    let id = try #require(UUID(uuidString: datasetID))
    let store = try await kit.datasetStore(for: handle)
    let rows = try await store.queryRows(
        id: id, predicate: nil, orderBy: [], limit: nil, offset: nil, columns: nil)
    var byKey: [String: [String: TypedValue]] = [:]
    for row in rows {
        guard case .text(let key)? = row.values["key"] else {
            Issue.record("stored row has no text key: \(row.values)")
            continue
        }
        byKey[key] = row.values
    }
    return byKey
}
