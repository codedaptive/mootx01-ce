import Foundation

/// One entry in the session ledger.
struct LedgerEntry: Sendable {
    /// The drawer id that was surfaced.
    let drawerID: String
    /// Wall-clock time when the drawer was surfaced by `moot_memory_search`.
    /// Stored as a `Date` so callers can pass it directly to GLK.
    let surfacedAt: Date
}
