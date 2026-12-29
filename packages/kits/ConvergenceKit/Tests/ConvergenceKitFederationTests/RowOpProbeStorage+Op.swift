// RowOpProbeStorage.Op: the row and kit-schema operations the probe logs.

import Foundation
@testable import ConvergenceKitFederation
@testable import ConvergenceKit
import SubstrateTypes
import PersistenceKit

extension RowOpProbeStorage {
    /// One row operation of `RowStore`; the sync-tagged variants are their own
    /// case. `schemaVersion` and `openExisting` are the two kit-schema calls,
    /// whose `Call.table` holds the kit ID.
    enum Op: String, Sendable, CaseIterable {
        case insert, upsert, update, delete, query, count, insertSync, upsertSync, deleteSync
        case schemaVersion, openExisting
    }
}
