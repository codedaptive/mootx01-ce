import PersistenceKit
import Testing

@Suite struct StorageErrorClassTests {
    @Test(arguments: [
        (StorageError.notAPersistenceKitStore(location: "estate"), StorageErrorClass.notAPersistenceKitStore),
        (.backendUnavailable(reason: "offline"), .backendUnavailable),
        (.schemaMismatch(expected: 2, actual: 1), .schemaMismatch),
        (.migrationFailed(version: 2, reason: "failure"), .migrationFailed),
        (.storageLayoutRequiresMigration(storedVersion: 1, currentVersion: 2), .storageLayoutRequiresMigration),
        (.frozenSchemaRequiresMigration(kitID: "kit", storedVersion: 1, declaredVersion: 2), .frozenSchemaRequiresMigration),
        (.constraintViolation(detail: "constraint"), .constraintViolation),
        (.poolExhausted(timeout: 1.5), .poolExhausted),
        (.transactionConflict(detail: "conflict"), .transactionConflict),
        (.transactionEnded(detail: "ended"), .transactionEnded),
        (.typeMismatch(column: "name", expected: .text, actual: "integer"), .typeMismatch),
        (.rowNotFound(table: "records", key: "a"), .rowNotFound),
        (.duplicateKey(table: "records", key: "a"), .duplicateKey),
        (.invalidQuery(detail: "query"), .invalidQuery),
        (.appendOnlyViolation(table: "records"), .appendOnlyViolation),
        (.backendError(underlying: "failure"), .backendError),
        (.corruptStoredValue(table: "records", column: "name", storedText: "bad"), .corruptStoredValue),
        (.invalidConfiguration(reason: "invalid"), .invalidConfiguration),
        (.featureGated(feature: "feature"), .featureGated),
        (.invalidIdentifier(name: "invalid"), .invalidIdentifier),
        (.undeclaredColumn(table: "records", column: "name"), .undeclaredColumn),
        (.sqliteInitializeFailed(rc: 1), .sqliteInitializeFailed),
    ])
    func everyCaseMapsToItsClass(_ row: (StorageError, StorageErrorClass)) {
        #expect(row.0.errorClass == row.1)
    }
}
