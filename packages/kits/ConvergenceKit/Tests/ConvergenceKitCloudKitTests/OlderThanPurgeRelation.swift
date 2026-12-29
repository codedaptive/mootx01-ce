// OlderThanPurgeRelation: an outbox entry's time against the remote write's, for CloudKitOlderThanPurgeAtomicityTests.

/// An outbox entry's time against the remote write's time, for the strict older-than
/// filter. `absent` seeds no entry for the target row, so the purge matches zero rows.
enum OlderThanPurgeRelation: CaseIterable, Sendable {
    case older, equal, newer, absent

    /// The target row's entry time, or nil when no entry is seeded.
    var entryTime: Int64? {
        switch self {
        case .older: return OlderThanPurgeTime.outbox
        case .equal: return OlderThanPurgeTime.remote
        case .newer: return OlderThanPurgeTime.newer
        case .absent: return nil
        }
    }

    var expectedRemoved: Int { self == .older ? 1 : 0 }

    /// Entries the target row keeps after the purge.
    var expectedRemaining: Int { entryTime == nil ? 0 : 1 - expectedRemoved }
}
