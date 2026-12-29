extension StorageError {
    public var errorClass: StorageErrorClass {
        switch self {
        case .notAPersistenceKitStore: return .notAPersistenceKitStore
        case .backendUnavailable: return .backendUnavailable
        case .schemaMismatch: return .schemaMismatch
        case .migrationFailed: return .migrationFailed
        case .storageLayoutRequiresMigration: return .storageLayoutRequiresMigration
        case .frozenSchemaRequiresMigration: return .frozenSchemaRequiresMigration
        case .constraintViolation: return .constraintViolation
        case .poolExhausted: return .poolExhausted
        case .transactionConflict: return .transactionConflict
        case .transactionEnded: return .transactionEnded
        case .typeMismatch: return .typeMismatch
        case .rowNotFound: return .rowNotFound
        case .duplicateKey: return .duplicateKey
        case .invalidQuery: return .invalidQuery
        case .appendOnlyViolation: return .appendOnlyViolation
        case .backendError: return .backendError
        case .corruptStoredValue: return .corruptStoredValue
        case .invalidConfiguration: return .invalidConfiguration
        case .featureGated: return .featureGated
        case .invalidIdentifier: return .invalidIdentifier
        case .undeclaredColumn: return .undeclaredColumn
        case .sqliteInitializeFailed: return .sqliteInitializeFailed
        }
    }
}
