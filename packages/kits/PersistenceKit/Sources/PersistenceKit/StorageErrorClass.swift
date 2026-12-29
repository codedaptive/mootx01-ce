public enum StorageErrorClass: Equatable, Hashable, Sendable {
    case notAPersistenceKitStore
    case backendUnavailable
    case schemaMismatch
    case migrationFailed
    case storageLayoutRequiresMigration
    case frozenSchemaRequiresMigration
    case constraintViolation
    case poolExhausted
    case transactionConflict
    case transactionEnded
    case typeMismatch
    case rowNotFound
    case duplicateKey
    case invalidQuery
    case appendOnlyViolation
    case backendError
    case corruptStoredValue
    case invalidConfiguration
    case featureGated
    case invalidIdentifier
    case undeclaredColumn
    case sqliteInitializeFailed
}
