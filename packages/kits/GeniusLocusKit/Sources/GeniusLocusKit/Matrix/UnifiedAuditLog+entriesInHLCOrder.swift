// UnifiedAuditLog+entriesInHLCOrder.swift
//
// The HLC-ordered entry sequence the matrix tier rebuilds from (MatrixTier.swift).

import Foundation

// MARK: - HLC ordering helper

extension UnifiedAuditLog {
    /// Stable HLC-ordered entry sequence — thin wrapper over the
    /// log's canonical `orderedEntries` accessor, named to read
    /// fluently at the matrix-tier rebuild call site.
    func entriesInHLCOrder() -> [UnifiedAuditEntry] {
        return orderedEntries
    }
}
