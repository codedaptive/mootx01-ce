// LANLedgerEntry.swift
// One capture-ledger.json entry as the LAN eligibility engine reads it.

import Foundation

// MARK: - Ledger entry (mirror of LedgerEntry)

/// One entry from capture-ledger.json.
///
/// This mirrors `LedgerEntry` (LedgerEntry.swift). A local
/// definition is used rather than sharing the type because:
///   - The capture coordinator owns LedgerEntry; this reader keeps its own view.
///   - The fields we need (sensitivity, exportEligible, lanEligible) are a stable
///     subset of the ledger format; the coordinator need not know about recordID,
///     destinationID, etc.
/// Both types must decode the same JSON, so the Codable keys must match exactly.
struct LANLedgerEntry: Codable, Sendable {
    let recordID: String
    let destinationID: String
    let sensitivity: String
    let exportEligible: Bool
    let lanEligible: Bool
}
