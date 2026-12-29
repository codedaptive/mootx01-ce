#if GLK_MIGRATION_V1_5_TO_V1_6
import CorpusKit
import Foundation
import MootProductIdentity
import GeniusLocusKit
import PersistenceKit
import os.log

/// Errors thrown by the index-composition column-drop migration capsule.
public enum IndexCompositionColumnDropMigrationError: Error, Sendable, Equatable,
    CustomStringConvertible
{
    /// The estate's storage backend could not be accessed.
    case storageUnavailable(reason: String)
    /// CorpusKit's checkpoint ladder could not be replayed or its ledger read.
    case ladderFailed(reason: String)
    /// The estate-format stamp could not be written.
    case stampFailed(reason: String)

    public var description: String {
        switch self {
        case let .storageUnavailable(reason):
            return "index-composition column-drop migration: storage unavailable — \(reason)"
        case let .ladderFailed(reason):
            return "index-composition column-drop migration: checkpoint ladder failed — \(reason)"
        case let .stampFailed(reason):
            return "index-composition column-drop migration: estate-format stamp failed — \(reason)"
        }
    }
}
#endif
