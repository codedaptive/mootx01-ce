// GSetAuditLog+Queries.swift

import Foundation

extension GSetAuditLog {
    /// Number of distinct entries.
    public var count: Int { return entries.count }

    /// All entries in ascending (HLC, byte-lex id) order. Projection
    /// (cookbook § 5.3) applies these to a fresh state to compute the visible estate.
    public var orderedEntries: [AuditEntry] {
        return entries.values.sorted { $0.hlc == $1.hlc ? $0.id.lexicographicallyPrecedes($1.id) : $0.hlc < $1.hlc }
    }

    /// Entries scoped to a single row, in ascending (HLC, byte-lex id) order.
    /// Drives the row-state automaton (cookbook § 9).
    public func entries(forRow rowID: UUID) -> [AuditEntry] {
        return entries.values
            .filter { $0.rowID == rowID }
            .sorted { $0.hlc == $1.hlc ? $0.id.lexicographicallyPrecedes($1.id) : $0.hlc < $1.hlc }
    }

    /// Entries strictly after a given HLC, in ascending (HLC, byte-lex id)
    /// order. Used by the sync protocol to ship the delta to a peer.
    public func entries(since cutoff: HLC) -> [AuditEntry] {
        return entries.values
            .filter { $0.hlc > cutoff }
            .sorted { $0.hlc == $1.hlc ? $0.id.lexicographicallyPrecedes($1.id) : $0.hlc < $1.hlc }
    }
}
