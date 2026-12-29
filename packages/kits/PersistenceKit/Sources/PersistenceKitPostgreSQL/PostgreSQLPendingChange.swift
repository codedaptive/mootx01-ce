// PostgreSQLPendingChange.swift
//
// One pending row or blob change.

import Foundation
import PersistenceKit

/// One row or blob change, preserving their shared transaction write order.
enum PostgreSQLPendingChange: Sendable {
    case row(TableChange)
    case blob(BlobChange)
}
