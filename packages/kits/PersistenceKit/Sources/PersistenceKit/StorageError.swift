import EstateEncryption
import Foundation

public enum StorageError: Error, Sendable, Equatable, CustomStringConvertible {
    case notAPersistenceKitStore(location: String)
    case backendUnavailable(reason: String)
    case schemaMismatch(expected: Int, actual: Int)
    case migrationFailed(version: Int, reason: String)
    case storageLayoutRequiresMigration(storedVersion: Int, currentVersion: Int)
    case frozenSchemaRequiresMigration(kitID: String, storedVersion: Int, declaredVersion: Int)
    case constraintViolation(detail: String)
    case poolExhausted(timeout: TimeInterval)
    case transactionConflict(detail: String)
    /// The open transaction ended underneath its block after a failed
    /// statement: SQLite rolled the whole transaction back by itself (a full
    /// disk or an I/O error), or a PostgreSQL statement failed and the server
    /// aborted the transaction. The block fails with this error; no operation
    /// the block makes after the error, and no COMMIT, reaches the database
    /// (PERSISTENCEKIT_SPEC B-2c).
    case transactionEnded(detail: String)
    case typeMismatch(column: String, expected: ColumnType, actual: String)
    case rowNotFound(table: String, key: String)
    case duplicateKey(table: String, key: String)
    case invalidQuery(detail: String)
    case appendOnlyViolation(table: String)
    case backendError(underlying: String)
    /// A stored value could not be parsed back to its declared type. The
    /// `storedText` field carries the raw string from SQLite for diagnosis.
    /// This is thrown instead of silently substituting a default (e.g. a random
    /// UUID or epoch-0 timestamp) so callers know their data is corrupt.
    case corruptStoredValue(table: String, column: String, storedText: String)
    /// The supplied `EstateConfiguration` contains a value that is invalid for
    /// the current platform or runtime. For example, selecting `.nlTagger` on
    /// a non-Apple platform (where `NaturalLanguage` is unavailable) produces
    /// this error at configuration validation time. A PostgreSQL connection
    /// string the parser refuses raises it at open, with the reason `invalid
    /// connection string: <reason>` and never the string, which carries the
    /// password (PERSISTENCEKIT_SPEC I-9a). Fail-closed: an invalid
    /// configuration is rejected before any storage is opened.
    case invalidConfiguration(reason: String)
    /// A storage surface is gated off until its prerequisites land.
    /// The `feature` string names the gate so the caller knows which
    /// capability is unavailable and why.
    ///
    /// The as-of query gate stays closed until lineage-wide expunge
    /// and the erasure overlay are both implemented, preventing
    /// the governance defect where an as-of read resurfaces un-erased payload
    /// from a superseded lineage version.
    case featureGated(feature: String)
    /// A caller-supplied SQL identifier (column name, table name) contains
    /// characters outside the safe set `[A-Za-z_][A-Za-z0-9_]*`. Allowing
    /// arbitrary identifiers into a dynamically-constructed SELECT list is a
    /// SQL-injection vector even when the name is double-quoted, because a
    /// name containing `"` can break out of the quoting and alter the query.
    case invalidIdentifier(name: String)
    case undeclaredColumn(table: String, column: String)
    /// SQLite's recorded process initialisation failed. An open routed through
    /// `SQLiteOpen.sqliteOpenV2`, or the encrypted-estate mint scan, throws this
    /// before opening a handle; every later routed open in the process is
    /// refused until the process restarts (R-272).
    case sqliteInitializeFailed(rc: Int32)

    public var description: String {
        switch self {
        case let .notAPersistenceKitStore(location):
            return "not a PersistenceKit store: \(location) holds tables but no PersistenceKit schema ledger and no _storagekit_audit table; nothing was written"
        case let .backendUnavailable(reason):
            return "backend unavailable: \(reason)"
        case let .schemaMismatch(expected, actual):
            return "schema mismatch: expected v\(expected), got v\(actual)"
        case let .migrationFailed(version, reason):
            return "migration to v\(version) failed: \(reason)"
        case let .storageLayoutRequiresMigration(storedVersion, currentVersion):
            return "storage layout requires migration: \(StorageLayoutLedger.kitID) at \(storedVersion), current \(currentVersion); run mootx01 upgrade"
        case let .frozenSchemaRequiresMigration(kitID, _, _):
            return "frozen schema requires migration: \(kitID); run mootx01 upgrade"
        case let .constraintViolation(detail):
            return "constraint violation: \(detail)"
        case let .poolExhausted(timeout):
            return "connection pool exhausted after \(float64DisplayText(timeout))s"
        case let .transactionConflict(detail):
            return "transaction conflict: \(detail)"
        case let .transactionEnded(detail):
            return "transaction ended: \(detail)"
        case let .typeMismatch(column, expected, actual):
            return "type mismatch on column \(column): expected \(expected.rawValue), got \(actual)"
        case let .rowNotFound(table, key):
            return "row not found: \(table).\(key)"
        case let .duplicateKey(table, key):
            return "duplicate key in \(table): \(key)"
        case let .invalidQuery(detail):
            return "invalid query: \(detail)"
        case let .appendOnlyViolation(table):
            return "table \(table) is append-only"
        case let .backendError(underlying):
            return "backend error: \(underlying)"
        case let .corruptStoredValue(table, column, storedText):
            return "corrupt stored value in \(table).\(column): cannot parse \(EstateEncryptionMigrator.quotedForDisplay(storedText))"
        case let .invalidConfiguration(reason):
            return "invalid estate configuration: \(reason)"
        case let .featureGated(feature):
            return "feature gated: \(feature) is not yet enabled"
        case let .invalidIdentifier(name):
            return "invalid SQL identifier: \(EstateEncryptionMigrator.quotedForDisplay(name)) — only [A-Za-z_][A-Za-z0-9_]* is allowed"
        case let .undeclaredColumn(table, column):
            return "projected read refused: table \(table) does not declare column \(column)"
        case let .sqliteInitializeFailed(rc):
            return "SQLite failed to initialise in this process (rc=\(rc)); every open routed through sqliteOpenV2 is refused until the process restarts, and nothing was opened"
        }
    }
}
