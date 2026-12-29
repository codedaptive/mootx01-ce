import PersistenceKitConformance
import PersistenceKitSQLiteTestSupport
// OpenExistingWrapperTests.swift
// The forwarding wrappers hand openExisting to the inner store.

import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import SQLCipher
import Testing

/// Both forwarding wrappers hand openExisting to the inner store. A refusal from
/// the inner store arrives as its own constraintViolation, not as featureGated, and
/// an accepted declaration does not throw.
@Suite(.persistenceScratchDirectory)
struct OpenExistingWrapperTests {

    @Test func faultingStorageForwardsOpenExisting() async throws {
        let url = PersistenceScratchDirectory.url("estate.sqlite")
        let setup = try makePlaintextSQLiteStorage(url)
        try await setup.seedLegacy(version: 3)
        await setup.close()

        let inner = try makePlaintextSQLiteStorage(url)
        let wrapped = FaultingStorage(wrapping: inner, cell: FaultCell(table: "none"))
        let refusal = await thrownStorageError { try await wrapped.openExisting(schema: openExistingLegacySchema(version: 2)) }
        #expect(refusal == StorageError.schemaMismatch(expected: 2, actual: 3))
        try await wrapped.openExisting(schema: openExistingLegacySchema(version: 3))
        let present = try await wrapped.tableExists("legacy")
        #expect(present)
        await inner.close()
    }

    @Test func blockHandleOnlyStorageForwardsOpenExisting() async throws {
        let url = PersistenceScratchDirectory.url("estate.sqlite")
        let setup = try makePlaintextSQLiteStorage(url)
        try await setup.seedLegacy(version: 3)
        await setup.close()

        let inner = try makePlaintextSQLiteStorage(url)
        let wrapped = BlockHandleOnlyStorage(wrapping: inner)
        let refusal = await thrownStorageError { try await wrapped.openExisting(schema: openExistingLegacySchema(version: 2)) }
        #expect(refusal == StorageError.schemaMismatch(expected: 2, actual: 3))
        try await wrapped.openExisting(schema: openExistingLegacySchema(version: 3))
        let present = try await wrapped.tableExists("legacy")
        #expect(present)
        await inner.close()
    }
}
