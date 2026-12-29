// PostgreSQLRowKeyConformanceTests.swift
// Row-key parity (settled rule S-55, V1 to V6, and the B-11 cases) on a live PostgreSQL database.
// Each fixture runs twice: on the storage's pooled row store, and in a transaction, whose changes
// arrive after COMMIT. Live on POSTGRES_TEST_URL: without it the suite is reported
// skipped, not passed, unless POSTGRES_TEST_REQUIRED is exactly 1, when every case
// runs and fails on the missing URL.

import Testing
import Foundation
import PersistenceKit
@testable import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import PersistenceKitConformance

@Suite(.enabled(if: PostgreSQLTestDatabase.liveTestsNotSkipped, PostgreSQLTestDatabase.skippedMessage))
struct PostgreSQLRowKeyConformanceTests {
    /// Runs `body` on a runner whose storages live in databases of their own. The databases
    /// are dropped after `body` on every path, and the storages close first, as in
    /// PostgreSQLConformanceTests. A required run with no URL fails here.
    private func onFreshDatabase(_ body: (ConformanceRunner) async throws -> Void) async throws {
        let base = try PostgreSQLTestDatabase.requireBaseURL()
        let databases = PostgreSQLTestDatabaseSet(base: base)
        let runner = ConformanceRunner(backendName: "PostgreSQL", marker: { storage, change in
            guard let storage = storage as? PostgreSQLStorage else {
                Issue.record("Unexpected conformance backend")
                return
            }
            storage.backend.observerRegistry.deliver(.row(change))
        }, migrate: { storage, schema in
            let durable = try #require(storage as? PostgreSQLStorage)
            let statements = try schema.migrations.flatMap(\.operations).map { operation in
                guard case .custom(_, let sql?) = operation else {
                    throw StorageError.backendError(underlying: "Expected row-key fixture SQL")
                }
                return sql
            }
            try await durable.executeFixtureSQL(statements)
        }) {
            try await databases.makeStorage(poolSize: 2)
        }
        do {
            try await body(runner)
        } catch {
            await databases.dropAll()
            throw error
        }
        await databases.dropAll()
    }

    // Pooled row store. The fixtures live in ConformanceRunner, which says what each one covers.

    @Test func noKeyRowIdInsertUpdateDeleteShareOneKey() async throws {
        try await onFreshDatabase { try await $0.noKeyRowIdInsertUpdateDeleteShareOneKey(path: .pooled) }
    }

    @Test func noKeyDuplicateRowIdInsertsBothKeyedByRowId() async throws {
        try await onFreshDatabase { try await $0.noKeyDuplicateRowIdInsertsBothKeyedByRowId(path: .pooled) }
    }

    @Test func noKeyUpsertKeysFromRowId() async throws {
        try await onFreshDatabase { try await $0.noKeyUpsertKeysFromRowId(path: .pooled) }
    }

    @Test func noKeyUndecodableRowIdInsertMintsKey() async throws {
        try await onFreshDatabase { try await $0.noKeyUndecodableRowIdInsertMintsKey(path: .pooled) }
    }

    @Test func noKeyNoRowIdKeepsS45Rule() async throws {
        try await onFreshDatabase { try await $0.noKeyNoRowIdKeepsS45Rule(path: .pooled) }
    }

    // Transaction row store: the same statements inside one transaction, committed at the end.

    @Test func noKeyRowIdInsertUpdateDeleteShareOneKeyInTransaction() async throws {
        try await onFreshDatabase { try await $0.noKeyRowIdInsertUpdateDeleteShareOneKey(path: .transaction) }
    }

    @Test func noKeyDuplicateRowIdInsertsBothKeyedByRowIdInTransaction() async throws {
        try await onFreshDatabase { try await $0.noKeyDuplicateRowIdInsertsBothKeyedByRowId(path: .transaction) }
    }

    @Test func noKeyUpsertKeysFromRowIdInTransaction() async throws {
        try await onFreshDatabase { try await $0.noKeyUpsertKeysFromRowId(path: .transaction) }
    }

    @Test func noKeyUndecodableRowIdInsertMintsKeyInTransaction() async throws {
        try await onFreshDatabase { try await $0.noKeyUndecodableRowIdInsertMintsKey(path: .transaction) }
    }

    @Test func noKeyNoRowIdKeepsS45RuleInTransaction() async throws {
        try await onFreshDatabase { try await $0.noKeyNoRowIdKeepsS45Rule(path: .transaction) }
    }

    // The B-11 cases beyond V1 to V6, on the pooled row store.

    @Test func updateCarriesPostUpdateKey() async throws {
        try await onFreshDatabase { try await $0.updateCarriesPostUpdateKey(path: .pooled) }
    }

    @Test func compositeKeyKeysFromFirstColumn() async throws {
        try await onFreshDatabase { try await $0.compositeKeyKeysFromFirstColumn(path: .pooled) }
    }

    @Test func noKeyUndecodableRowIdUpdateAndDeleteRecordNoChange() async throws {
        try await onFreshDatabase { try await $0.noKeyUndecodableRowIdUpdateAndDeleteRecordNoChange(path: .pooled) }
    }

    @Test func noKeyUpsertWithoutRowIdKeysFromStoredRowId() async throws {
        try await onFreshDatabase { try await $0.noKeyUpsertWithoutRowIdKeysFromStoredRowId(path: .pooled) }
    }

    @Test func noKeyUpsertOverUndecodableStoredRowIdRecordsNoChange() async throws {
        try await onFreshDatabase { try await $0.noKeyUpsertOverUndecodableStoredRowIdRecordsNoChange(path: .pooled) }
    }

    @Test func noKeyUpsertWritingUndecodableRowIdKeysFromStoredRowId() async throws {
        try await onFreshDatabase { try await $0.noKeyUpsertWritingUndecodableRowIdKeysFromStoredRowId(path: .pooled) }
    }

    @Test func upsertThatChangesNothingRecordsNoChange() async throws {
        try await onFreshDatabase { try await $0.upsertThatChangesNothingRecordsNoChange(path: .pooled) }
    }

    @Test func upsertWithIdenticalValuesStillRecordsChange() async throws {
        try await onFreshDatabase { try await $0.upsertWithIdenticalValuesStillRecordsChange(path: .pooled) }
    }

    // The B-11 cases beyond V1 to V6, in a transaction that commits after the statements.

    @Test func updateCarriesPostUpdateKeyInTransaction() async throws {
        try await onFreshDatabase { try await $0.updateCarriesPostUpdateKey(path: .transaction) }
    }

    @Test func compositeKeyKeysFromFirstColumnInTransaction() async throws {
        try await onFreshDatabase { try await $0.compositeKeyKeysFromFirstColumn(path: .transaction) }
    }

    @Test func noKeyUndecodableRowIdUpdateAndDeleteRecordNoChangeInTransaction() async throws {
        try await onFreshDatabase { try await $0.noKeyUndecodableRowIdUpdateAndDeleteRecordNoChange(path: .transaction) }
    }

    @Test func noKeyUpsertWithoutRowIdKeysFromStoredRowIdInTransaction() async throws {
        try await onFreshDatabase { try await $0.noKeyUpsertWithoutRowIdKeysFromStoredRowId(path: .transaction) }
    }

    @Test func noKeyUpsertOverUndecodableStoredRowIdRecordsNoChangeInTransaction() async throws {
        try await onFreshDatabase { try await $0.noKeyUpsertOverUndecodableStoredRowIdRecordsNoChange(path: .transaction) }
    }

    @Test func noKeyUpsertWritingUndecodableRowIdKeysFromStoredRowIdInTransaction() async throws {
        try await onFreshDatabase { try await $0.noKeyUpsertWritingUndecodableRowIdKeysFromStoredRowId(path: .transaction) }
    }

    @Test func upsertThatChangesNothingRecordsNoChangeInTransaction() async throws {
        try await onFreshDatabase { try await $0.upsertThatChangesNothingRecordsNoChange(path: .transaction) }
    }

    @Test func upsertWithIdenticalValuesStillRecordsChangeInTransaction() async throws {
        try await onFreshDatabase { try await $0.upsertWithIdenticalValuesStillRecordsChange(path: .transaction) }
    }
}
