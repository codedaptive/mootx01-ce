// LedgerEntry.swift
// One entry of the durable capture request ledger (capture-ledger.json).

/// A single entry in the durable request ledger.
///
/// Stored as Codable so the ledger file survives restarts and round-trips through JSON.
/// lanEligible has no Drawer bitmap bit; this entry and the recovery marker persist it.
struct LedgerEntry: Codable, Sendable {
    /// The UUID of the Drawer row written for this request.
    let recordID: String
    /// Policy fields are persisted verbatim so an exact retry returns the original
    /// policy without re-querying the estate, which may have changed the drawer since.
    let destinationID: String
    let sensitivity: String
    let exportEligible: Bool
    let lanEligible: Bool
}
