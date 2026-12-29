// CorruptReadBackTests.swift
//
// Verifies that the SQLite backend throws StorageError.corruptStoredValue
// when a stored TEXT value cannot be parsed to its declared column type.
//
// Strategy: write a valid row via the public RowStore API, then corrupt the
// stored value directly via a raw SQLite UPDATE (bypassing the kit's value
// codec), then attempt a read-back and assert the structured error — never
// a silently wrong value (random UUID, epoch-0 timestamp, etc.).
//
// The type-tolerant decode path (valid value in the wrong column affinity —
// e.g. an INTEGER where TEXT is expected) is distinct from parse failure and
// is NOT tested here; that path is intentionally lenient for cross-backend
// parity reasons and must stay unchanged.

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
import PersistenceKitSQLite
import SQLCipher
import PersistenceKitTestSupport

// MARK: - UUID corruption

@Suite("SQLite fail-loud corrupt UUID read-back", .persistenceScratchDirectory)
struct SQLiteCorruptUUIDReadBackTests {

    @Test("corrupt UUID column throws corruptStoredValue, not random UUID")
    func corruptUUIDColumnThrows() async throws {
        let (storage, dbURL) = try corruptReadBackMakeStorage()
        try await storage.open(schema: makeSchema())

        let rowID = UUID()
        let validRefID = UUID()
        _ = try await storage.rowStore.insert(
            table: "items",
            values: [
                "row_id": .uuid(rowID),
                "ref_id": .uuid(validRefID),
                "label": .text("original")
            ]
        )

        // Verify clean round-trip before corruption.
        let cleanRows = try await storage.rowStore.query(
            table: "items",
            where: .eq(Column(table: "items", name: "row_id"), .uuid(rowID))
        )
        #expect(cleanRows.count == 1)
        guard case .uuid(let cleanRef) = cleanRows[0]["ref_id"] else {
            Issue.record("expected .uuid before corruption"); return
        }
        #expect(cleanRef == validRefID)

        // Close storage before raw SQL surgery so WAL is checkpointed.
        await storage.close()

        // Corrupt the ref_id column with a string that is not a valid UUID.
        let corruptSQL = "UPDATE \"items\" SET \"ref_id\" = 'NOT-A-UUID' WHERE \"row_id\" = '\(rowID.uuidString)'"
        try rawSQLFileExec(dbURL, corruptSQL)

        // Reopen and attempt read-back — must throw, not silently substitute.
        let storage2 = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: dbURL, busyTimeout: 5.0)
        ))
        try await storage2.open(schema: makeSchema())

        await #expect(throws: StorageError.corruptStoredValue(
            table: "items",
            column: "ref_id",
            storedText: "NOT-A-UUID"
        )) {
            _ = try await storage2.rowStore.query(
                table: "items",
                where: .eq(Column(table: "items", name: "row_id"), .uuid(rowID))
            )
        }

        await storage2.close()
    }

    @Test("valid UUID string still reads back as .uuid after fix")
    func validUUIDRoundTrip() async throws {
        let (storage, _) = try corruptReadBackMakeStorage()
        try await storage.open(schema: makeSchema())

        let rowID = UUID()
        let refID = UUID()
        _ = try await storage.rowStore.insert(
            table: "items",
            values: [
                "row_id": .uuid(rowID),
                "ref_id": .uuid(refID),
                "label": .text("valid")
            ]
        )
        let rows = try await storage.rowStore.query(
            table: "items",
            where: .eq(Column(table: "items", name: "row_id"), .uuid(rowID))
        )
        #expect(rows.count == 1)
        guard case .uuid(let readBack) = rows[0]["ref_id"] else {
            Issue.record("expected .uuid"); return
        }
        #expect(readBack == refID)
        await storage.close()
    }
}

// MARK: - Timestamp corruption

@Suite("SQLite fail-loud corrupt timestamp read-back", .persistenceScratchDirectory)
struct SQLiteCorruptTimestampReadBackTests {

    @Test("corrupt timestamp column throws corruptStoredValue, not epoch-0")
    func corruptTimestampColumnThrows() async throws {
        let (storage, dbURL) = try corruptReadBackMakeStorage()
        try await storage.open(schema: makeSchema())

        let rowID = UUID()
        let validDate = Date(timeIntervalSince1970: 1_700_000_000)
        _ = try await storage.rowStore.insert(
            table: "events",
            values: [
                "row_id": .uuid(rowID),
                "captured_at": .timestamp(validDate)
            ]
        )

        await storage.close()

        // Corrupt the timestamp with a string that is not ISO-8601.
        let corruptSQL = "UPDATE \"events\" SET \"captured_at\" = 'definitely-not-a-date' WHERE \"row_id\" = '\(rowID.uuidString)'"
        try rawSQLFileExec(dbURL, corruptSQL)

        let storage2 = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: dbURL, busyTimeout: 5.0)
        ))
        try await storage2.open(schema: makeSchema())

        await #expect(throws: StorageError.corruptStoredValue(
            table: "events",
            column: "captured_at",
            storedText: "definitely-not-a-date"
        )) {
            _ = try await storage2.rowStore.query(
                table: "events",
                where: .eq(Column(table: "events", name: "row_id"), .uuid(rowID))
            )
        }

        await storage2.close()
    }

    @Test("valid ISO-8601 timestamp still reads back correctly after fix")
    func validTimestampRoundTrip() async throws {
        let (storage, _) = try corruptReadBackMakeStorage()
        try await storage.open(schema: makeSchema())

        let rowID = UUID()
        let originalDate = Date(timeIntervalSince1970: 1_700_000_000)
        _ = try await storage.rowStore.insert(
            table: "events",
            values: [
                "row_id": .uuid(rowID),
                "captured_at": .timestamp(originalDate)
            ]
        )
        let rows = try await storage.rowStore.query(
            table: "events",
            where: .eq(Column(table: "events", name: "row_id"), .uuid(rowID))
        )
        #expect(rows.count == 1)
        guard case .timestamp(let readBack) = rows[0]["captured_at"] else {
            Issue.record("expected .timestamp"); return
        }
        // ISO-8601 round-trip loses sub-second precision; compare to the second.
        #expect(abs(readBack.timeIntervalSince1970 - originalDate.timeIntervalSince1970) < 1.0)
        await storage.close()
    }
}
