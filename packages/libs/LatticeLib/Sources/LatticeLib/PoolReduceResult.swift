// PoolReduceResult.swift

import Foundation

// ─── Result type ──────────────────────────────────────────────────────────────

/// Summary of a pool reduction run.
public struct PoolReduceResult: Equatable, Sendable {

    /// Number of submission files successfully consumed and archived.
    public let consumed: Int

    /// Number of submission files quarantined (malformed JSON or version
    /// mismatch).
    public let quarantined: Int

    /// Number of novel tokens newly merged into the noun set.
    public let nounsAdded: Int

    /// Number of novel tokens newly merged into the verb set.
    public let verbsAdded: Int

    /// Number of entries skipped because the token was already table-resident,
    /// had an OTHER tag, or was a duplicate within this run.
    public let skipped: Int

    public init(
        consumed: Int,
        quarantined: Int,
        nounsAdded: Int,
        verbsAdded: Int,
        skipped: Int
    ) {
        self.consumed = consumed
        self.quarantined = quarantined
        self.nounsAdded = nounsAdded
        self.verbsAdded = verbsAdded
        self.skipped = skipped
    }

    /// True when no submission files were consumed or quarantined.
    public var isNoop: Bool {
        consumed == 0 && quarantined == 0
    }
}
