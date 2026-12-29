// SensitivityRetractionIDTests.swift
//
// `SensitivityFilteredStorage.retractAndLowerCeiling` names each retracted row
// by its id. A LocusKit id column is TEXT, so SQLite and PostgreSQL return it as
// `.text` in the letter case of the port that wrote it. The retraction derives the
// RowKey the outbound sync path derives (`RowKeyDerivation`): the UUID for either
// spelling, the derived key for a non-UUID id. A row with no id or an empty one is
// refused (`missingRowIdentifier`); the row store refuses to write such a row, so
// no case here builds one.

import Foundation
import Testing
import PersistenceKit
import PersistenceKitSQLite
@testable import LocusKit

@Suite("Sensitivity retraction reads a TEXT row id", .serialized, .scratchDirectory)
struct SensitivityRetractionIDTests {

    private static let table = "retraction_probe"
    /// adjectiveBitmap carrying `restricted` (sensitivity bits 6-11).
    private static let restricted = Int64(AdjectiveSensitivity.restricted.rawValue) << 6

    private func storage(_ url: URL) async throws -> SQLiteStorage {
        let storage = TestStorage.sqlite(url)
        try await storage.open(schema: SchemaDeclaration(kitID: "retraction-probe", version: 1, tables: [
            TableDeclaration(name: Self.table, columns: [
                ColumnDeclaration(name: "id", type: .text),
                ColumnDeclaration(name: "adjectiveBitmap", type: .int),
            ], primaryKey: ["id"]),
        ]))
        return storage
    }

    /// The row keys of the tombstones the retraction yields, each checked to be a
    /// delete on this table. Reads until `count` arrive or five seconds pass, so a
    /// retraction that yields fewer fails the expectation instead of hanging the suite.
    private static func retractedKeys(_ filtered: SensitivityFilteredStorage, expecting count: Int) async -> Set<UUID> {
        let stream = filtered._retractionStream
        return await withTaskGroup(of: Set<UUID>?.self) { group in
            group.addTask {
                var keys: Set<UUID> = []
                for await change in stream {
                    #expect(change.event == .delete && change.table == table)
                    if let key = change.rowKey { keys.insert(key) }
                    if keys.count == count { break }
                }
                return keys
            }
            group.addTask {
                try? await Task.sleep(for: .seconds(5))
                return nil
            }
            let first = await group.next() ?? nil
            group.cancelAll()
            return first ?? []
        }
    }

    @Test func aTextIdInEitherCaseIsRetractedUnderItsUUID() async throws {
        let url = TestStorage.tempURL()
        let base = try await storage(url)
        let swiftWritten = UUID(uuidString: "0A1B2C3D-4E5F-4A6B-8C7D-9E0F1A2B3C4D")!
        let rustWritten = UUID(uuidString: "1a1b2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d")!
        for text in [swiftWritten.uuidString, rustWritten.uuidString.lowercased()] {
            _ = try await base.rowStore.insert(table: Self.table, values: [
                "id": .text(text), "adjectiveBitmap": .int(Self.restricted),
            ])
        }
        let filtered = SensitivityFilteredStorage(wrapping: base, ceiling: .secret, now: TestInstant.clock)
        try await filtered.retractAndLowerCeiling(to: .elevated, tables: [Self.table])
        let keys = await Self.retractedKeys(filtered, expecting: 2)
        #expect(keys == [swiftWritten, rustWritten])
        #expect(filtered.syncCeiling == .elevated)
    }

    @Test func aNonUUIDIdIsRetractedAndDoesNotStopTheRest() async throws {
        let url = TestStorage.tempURL()
        let base = try await storage(url)
        let uuid = UUID(uuidString: "2A1B2C3D-4E5F-4A6B-8C7D-9E0F1A2B3C4D")!
        // The non-UUID row is written first, so the scan reaches it first.
        for text in ["a-not-a-uuid", uuid.uuidString] {
            _ = try await base.rowStore.insert(table: Self.table, values: [
                "id": .text(text), "adjectiveBitmap": .int(Self.restricted),
            ])
        }
        let filtered = SensitivityFilteredStorage(wrapping: base, ceiling: .secret, now: TestInstant.clock)
        try await filtered.retractAndLowerCeiling(to: .elevated, tables: [Self.table])
        let keys = await Self.retractedKeys(filtered, expecting: 2)
        #expect(keys == [uuid, RowKeyDerivation.deterministicRowKey(from: "a-not-a-uuid")])
    }
}
