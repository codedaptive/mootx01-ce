import Foundation
import LocusKit
import PersistenceKit

extension GrantStore {
    /// Decode rows this store read, as `decode` does, with the legacy-form
    /// refusal resolved against this estate's format stamp: on an estate at
    /// format 1.17 or later a `GrantError.legacyWireForm` becomes
    /// `GrantError.unconvertedWireForm`, naming the grant, because upgrade has
    /// nothing left to run. The stamp is read only on that refusal, never on
    /// a readable row. Below 1.17, with no stamp, or with a stamp that does
    /// not read, the refusal keeps the `mootx01 upgrade` fix-it; either way
    /// the grant is refused.
    func decoded(_ rows: [StorageRow]) async throws -> [StoredGrant] {
        var grants: [StoredGrant] = []
        grants.reserveCapacity(rows.count)
        for row in rows {
            do {
                grants.append(try Self.decode(row))
            } catch GrantError.legacyWireForm(let column) {
                throw await legacyRefusal(row: row, column: column)
            }
        }
        return grants
    }

    /// The refusal for a legacy-form `row`: `unconvertedWireForm` when the
    /// estate is stamped at 1.17 or later, `legacyWireForm` otherwise. `decode`
    /// parses the row id before the JSON columns, so a legacy refusal always
    /// comes from a row with a readable id.
    private func legacyRefusal(row: StorageRow, column: String) async -> GrantError {
        guard case .text(let text)? = row["id"], let id = UUID(uuidString: text),
              let found = try? await EstateFormatStore(storage: storage).readIfPresent(),
              found >= .v1_17
        else { return .legacyWireForm(column: column) }
        return .unconvertedWireForm(id: id, column: column)
    }
}
