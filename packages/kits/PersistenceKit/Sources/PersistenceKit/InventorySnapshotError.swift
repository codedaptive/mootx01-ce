// InventorySnapshotError.swift
//
// The errors of an `InventorySnapshot` capture that would exceed its limits.

import Foundation

public enum InventorySnapshotError: Error, Sendable, Equatable {
    case rowLimitExceeded(table: String, limit: Int)
    case byteLimitExceeded(limit: Int)
}
