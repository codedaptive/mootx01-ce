// IncrementalReplicationSession+PrimaryKey.swift
//
// Primary-key helpers for the incremental sync cycle.

import Foundation
import PersistenceKit
import SubstrateTypes

extension IncrementalReplicationSession {

    // MARK: - Primary-key helpers

    /// Pull the declared primary-key columns out of a row's values.
    ///
    /// Returns nil when any declared PK column is absent — the caller must
    /// treat that as a failure rather than reconciling on a partial key, since
    /// a partial key cannot distinguish two rows and would license deleting the
    /// wrong one. Static because it is called from inside the destination
    /// transaction's `@Sendable` closure and touches no session state.
    static func extractPKValues(
        from values: [String: TypedValue],
        columns: [String]
    ) -> [String: TypedValue]? {
        var out: [String: TypedValue] = [:]
        for col in columns {
            guard let v = values[col] else { return nil }
            out[col] = v
        }
        return out
    }
}
