import PersistenceKit

/// A refusal from the ObserverSink stats store.
public enum ObserverSinkError: Error, Sendable, Equatable, CustomStringConvertible {
    /// The stored schema must be upgraded before opening.
    case migrationRequired(stored: Int, required: Int)

    /// The underlying storage failure during open.
    case storage(StorageError)

    /// The upgrade instruction or the original storage diagnostic.
    public var description: String {
        switch self {
        case let .migrationRequired(stored, required):
            "ObserverSink stats store schema version \(stored) is below \(required); run mootx01 upgrade"
        case let .storage(error):
            error.description
        }
    }
}
