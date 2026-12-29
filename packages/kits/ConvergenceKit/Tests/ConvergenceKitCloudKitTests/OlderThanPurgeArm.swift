// OlderThanPurgeArm: the apply arms the older-than purge runs in, for CloudKitOlderThanPurgeAtomicityTests.

import ConvergenceKit

/// The apply arms the purge runs in, with the table policy each one uses.
/// Three tombstone arms and two upsert arms invoke the required older-than purge.
enum OlderThanPurgeArm: CaseIterable, Sendable {
    case tombstoneRemoteWins, tombstoneLWW, tombstoneFieldLevelLWW, upsertLWW, upsertRemoteWins

    var policy: ConflictPolicy {
        switch self {
        case .tombstoneRemoteWins, .upsertRemoteWins: return .remoteWins
        case .tombstoneLWW, .upsertLWW: return .lastWriterWinsByHLC
        case .tombstoneFieldLevelLWW: return .fieldLevelLWW
        }
    }

    var isTombstone: Bool {
        switch self {
        case .upsertLWW, .upsertRemoteWins: return false
        case .tombstoneRemoteWins, .tombstoneLWW, .tombstoneFieldLevelLWW: return true
        }
    }

    /// The `note` the row holds once the remote write has applied; nil for a tombstone.
    var remoteNote: String? { isTombstone ? nil : "remote" }
}
