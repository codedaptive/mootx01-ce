import Testing
import PersistenceKit
@testable import GeniusLocusKit

@Suite("Storage failures at the verb boundary")
struct VerbErrorRemapTests {
    @Test(arguments: [
        (StorageError.notAPersistenceKitStore(location: "db"), StorageErrorClass.notAPersistenceKitStore, "not a PersistenceKit store: db holds tables but no PersistenceKit schema ledger and no _storagekit_audit table; nothing was written"),
        (.backendUnavailable(reason: "disk"), .backendUnavailable, "backend unavailable: disk"),
        (.schemaMismatch(expected: 1, actual: 2), .schemaMismatch, "schema mismatch: expected v1, got v2"),
        (.migrationFailed(version: 2, reason: "disk"), .migrationFailed, "migration to v2 failed: disk"),
        (.storageLayoutRequiresMigration(storedVersion: 1, currentVersion: 2), .storageLayoutRequiresMigration, "storage layout requires migration: persistence-kit-layout at 1, current 2; run mootx01 upgrade"),
        (.frozenSchemaRequiresMigration(kitID: "kit", storedVersion: 1, declaredVersion: 2), .frozenSchemaRequiresMigration, "frozen schema requires migration: kit; run mootx01 upgrade"),
        (.constraintViolation(detail: "bad"), .constraintViolation, "constraint violation: bad"),
        (.poolExhausted(timeout: 2), .poolExhausted, "connection pool exhausted after 2s"),
        (.transactionConflict(detail: "busy"), .transactionConflict, "transaction conflict: busy"),
        (.transactionEnded(detail: "ended"), .transactionEnded, "transaction ended: ended"),
        (.typeMismatch(column: "c", expected: .text, actual: "a"), .typeMismatch, "type mismatch on column c: expected text, got a"),
        (.rowNotFound(table: "t", key: "k"), .rowNotFound, "row not found: t.k"),
        (.duplicateKey(table: "t", key: "k"), .duplicateKey, "duplicate key in t: k"),
        (.invalidQuery(detail: "bad"), .invalidQuery, "invalid query: bad"),
        (.appendOnlyViolation(table: "t"), .appendOnlyViolation, "table t is append-only"),
        (.backendError(underlying: "io"), .backendError, "backend error: io"),
        (.corruptStoredValue(table: "t", column: "c", storedText: "bad"), .corruptStoredValue, #"corrupt stored value in t.c: cannot parse "bad""#),
        (.invalidConfiguration(reason: "bad"), .invalidConfiguration, "invalid estate configuration: bad"),
        (.featureGated(feature: "f"), .featureGated, "feature gated: f is not yet enabled"),
        (.invalidIdentifier(name: "bad"), .invalidIdentifier, #"invalid SQL identifier: "bad" — only [A-Za-z_][A-Za-z0-9_]* is allowed"#),
        (.undeclaredColumn(table: "t", column: "c"), .undeclaredColumn, "projected read refused: table t does not declare column c"),
        (.sqliteInitializeFailed(rc: 5), .sqliteInitializeFailed, "SQLite failed to initialise in this process (rc=5); every open routed through sqliteOpenV2 is refused until the process restarts, and nothing was opened"),
    ])
    func remapStorageFailureKeepsClass(row: (StorageError, StorageErrorClass, String)) async {
        let mapped = await GeniusLocusKit().remap(verb: "capture", error: row.0)
        guard case let .underlyingStorageFailure(verb, errorClass, reason)? = mapped as? VerbError else {
            Issue.record("expected storage failure, got \(mapped)")
            return
        }
        #expect(verb == "capture")
        #expect(errorClass == row.1)
        #expect(reason == row.2)
    }

    @Test func underlyingStorageFailureDescription() {
        let error = VerbError.underlyingStorageFailure(verb: "capture", class: .backendUnavailable, reason: "disk full")
        #expect(error.description == "verb 'capture' failed in underlying estate: disk full")
    }
}
