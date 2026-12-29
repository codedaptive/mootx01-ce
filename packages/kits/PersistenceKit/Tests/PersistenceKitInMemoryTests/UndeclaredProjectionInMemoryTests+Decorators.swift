// UndeclaredProjectionInMemoryTests+Decorators.swift
//
// UndeclaredProjectionInMemoryTests: projected reads through CachingRowStore and
// HashingRowStore. The suite and its fixtures are in UndeclaredProjectionInMemoryTests.swift.

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing

extension UndeclaredProjectionInMemoryTests {

    // MARK: - Through CachingRowStore

    @Test func inmemoryProjectionThroughCachingRowStoreRefusesAnUndeclaredColumn() async throws {
        let storage = try await seededStorage()
        let cached = CachingRowStore(backing: storage.rowStore, config: Self.cacheConfig)
        await #expect(throws: Self.ghost) {
            _ = try await cached.query(
                table: "items", where: nil, orderBy: Self.byID, limit: nil, offset: nil,
                columns: ["id", "ghost"])
        }
        await #expect(throws: Self.ghost) {
            _ = try await cached.querySkipCorrupt(
                table: "items", where: nil, orderBy: Self.byID, limit: nil, offset: nil,
                columns: ["id", "ghost"])
        }
    }

    @Test func inmemoryProjectionOfDeclaredColumnsThroughCachingRowStoreIsUnchanged() async throws {
        let storage = try await seededStorage()
        let cached = CachingRowStore(backing: storage.rowStore, config: Self.cacheConfig)
        let rows = try await cached.query(
            table: "items", where: nil, orderBy: Self.byID, limit: nil, offset: nil,
            columns: ["id", "label"])
        #expect(rows.map(\.values) == Self.twinRows)
        let result = try await cached.querySkipCorrupt(
            table: "items", where: nil, orderBy: Self.byID, limit: nil, offset: nil,
            columns: ["id", "label"])
        #expect(result.skipped == 0)
        #expect(result.rows.map(\.values) == Self.twinRows)
    }

    // MARK: - Through HashingRowStore

    @Test func inmemoryProjectionThroughHashingRowStoreRefusesAnUndeclaredColumn() async throws {
        let storage = try await seededStorage()
        let hashed = hashing(storage.rowStore)
        await #expect(throws: Self.ghost) {
            _ = try await hashed.query(
                table: "items", where: nil, orderBy: Self.byID, limit: nil, offset: nil,
                columns: ["id", "ghost"])
        }
        await #expect(throws: Self.ghost) {
            _ = try await hashed.querySkipCorrupt(
                table: "items", where: nil, orderBy: Self.byID, limit: nil, offset: nil,
                columns: ["id", "ghost"])
        }
    }

    @Test func inmemoryProjectionOfDeclaredColumnsThroughHashingRowStoreIsUnchanged() async throws {
        let storage = try await seededStorage()
        let hashed = hashing(storage.rowStore)
        let rows = try await hashed.query(
            table: "items", where: nil, orderBy: Self.byID, limit: nil, offset: nil,
            columns: ["id", "label"])
        #expect(rows.map(\.values) == Self.twinRows)
        let result = try await hashed.querySkipCorrupt(
            table: "items", where: nil, orderBy: Self.byID, limit: nil, offset: nil,
            columns: ["id", "label"])
        #expect(result.skipped == 0)
        #expect(result.rows.map(\.values) == Self.twinRows)
    }
}
