extension StorageError {
    package func redactingPostgresSecrets(_ forms: PostgresSecretForms) -> StorageError {
        switch self {
        case let .notAPersistenceKitStore(location):
            .notAPersistenceKitStore(location: forms.redact(location))
        case let .backendUnavailable(reason):
            .backendUnavailable(reason: forms.redact(reason))
        case let .migrationFailed(version, reason):
            .migrationFailed(version: version, reason: forms.redact(reason))
        case let .frozenSchemaRequiresMigration(kitID, storedVersion, declaredVersion):
            .frozenSchemaRequiresMigration(
                kitID: forms.redact(kitID), storedVersion: storedVersion, declaredVersion: declaredVersion)
        case let .constraintViolation(detail):
            .constraintViolation(detail: forms.redact(detail))
        case let .transactionConflict(detail):
            .transactionConflict(detail: forms.redact(detail))
        case let .transactionEnded(detail):
            .transactionEnded(detail: forms.redact(detail))
        case let .typeMismatch(column, expected, actual):
            .typeMismatch(column: forms.redact(column), expected: expected, actual: forms.redact(actual))
        case let .rowNotFound(table, key):
            .rowNotFound(table: forms.redact(table), key: forms.redact(key))
        case let .duplicateKey(table, key):
            .duplicateKey(table: forms.redact(table), key: forms.redact(key))
        case let .invalidQuery(detail):
            .invalidQuery(detail: forms.redact(detail))
        case let .appendOnlyViolation(table):
            .appendOnlyViolation(table: forms.redact(table))
        case let .backendError(underlying):
            .backendError(underlying: forms.redact(underlying))
        case let .corruptStoredValue(table, column, storedText):
            .corruptStoredValue(
                table: forms.redact(table), column: forms.redact(column), storedText: forms.redact(storedText))
        case let .invalidConfiguration(reason):
            .invalidConfiguration(reason: forms.redact(reason))
        case let .featureGated(feature):
            .featureGated(feature: forms.redact(feature))
        case let .invalidIdentifier(name):
            .invalidIdentifier(name: forms.redact(name))
        case let .undeclaredColumn(table, column):
            .undeclaredColumn(table: forms.redact(table), column: forms.redact(column))
        case .schemaMismatch, .storageLayoutRequiresMigration, .poolExhausted, .sqliteInitializeFailed:
            self
        }
    }
}
