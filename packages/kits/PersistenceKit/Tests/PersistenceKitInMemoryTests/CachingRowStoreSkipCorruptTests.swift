// CachingRowStoreSkipCorruptTests.swift
//
// `CachingRowStore` forwards `querySkipCorrupt` to the store it wraps
// (PERSISTENCEKIT_SPEC § lenient scan), so the backing store's per-row skip
// runs instead of the protocol default, which drops the whole scan when the
// strict read raises on one row. A skip-corrupt result is never cached: it can
// be missing rows.
//
// The strict projected read (`query(... columns:)`) must be forwarded the same
// way, with its column list unchanged, and a row it narrows must never be
// admitted to the hot tier (S-170). The projection suite at the end of this file
// pins both.

import Testing
import Foundation
import PersistenceKit

/// A backing store whose strict read raises on one unreadable row and whose
/// lenient scan returns the readable row and counts the other, as the SQLite
/// and PostgreSQL row stores do.
private final class OneUnreadableRowStore: RowStore, @unchecked Sendable {
    let readable: StorageRow
    private let lock = NSLock()
    private var strictReads = 0

    init(readable: StorageRow) { self.readable = readable }

    var strictReadCount: Int { lock.withLock { strictReads } }

    func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        RowHandle(table: table, key: UUID())
    }
    func upsert(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
        RowHandle(table: table, key: UUID())
    }
    func update(table: String, values: [String: TypedValue], where: StoragePredicate) async throws -> Int { 0 }
    func delete(table: String, where: StoragePredicate) async throws -> Int { 0 }
    func query(
        table: String, where predicate: StoragePredicate?,
        orderBy: [OrderClause], limit: Int?, offset: Int?
    ) async throws -> [StorageRow] {
        lock.withLock { strictReads += 1 }
        throw StorageError.corruptStoredValue(table: table, column: "at", storedText: "unreadable")
    }
    func count(table: String, where predicate: StoragePredicate?) async throws -> Int { 2 }
    func querySkipCorrupt(
        table: String, where predicate: StoragePredicate?,
        orderBy: [OrderClause], limit: Int?, offset: Int?, columns: [String]?
    ) async throws -> (rows: [StorageRow], skipped: Int) {
        ([readable], 1)
    }
}

@Suite("CachingRowStore forwards the lenient scan")
struct CachingRowStoreSkipCorruptTests {

    private let enabled = EstateCacheConfig(enabled: true, ceilingBytes: 1 << 20, sensitivityThreshold: 0)

    @Test func theBackingStoresPerRowSkipRunsThroughTheCache() async throws {
        let id = UUID()
        let backing = OneUnreadableRowStore(readable: StorageRow(values: ["id": .uuid(id)]))
        let cached = CachingRowStore(backing: backing, config: enabled)
        let (rows, skipped) = try await cached.querySkipCorrupt(
            table: "things", where: nil, orderBy: [], limit: nil, offset: nil, columns: nil)
        #expect(rows.count == 1, "the readable row comes back")
        #expect(rows.first?["id"] == .uuid(id))
        #expect(skipped == 1, "the unreadable row is counted")
    }

    @Test func aSkipCorruptResultIsNeverCached() async throws {
        let id = UUID()
        let backing = OneUnreadableRowStore(readable: StorageRow(values: ["id": .uuid(id)]))
        let cached = CachingRowStore(backing: backing, config: enabled)
        let byKey: StoragePredicate = .eq(Column(table: "things", name: "id"), .uuid(id))
        _ = try await cached.querySkipCorrupt(
            table: "things", where: byKey, orderBy: [], limit: nil, offset: nil, columns: nil)
        // A strict read of the same key still goes to the backing store (and
        // raises there): the lenient result did not stand in for it.
        await #expect(throws: StorageError.self) {
            _ = try await cached.query(table: "things", where: byKey)
        }
        #expect(backing.strictReadCount == 1)
    }
}

/// A backing store whose reads honour a projection, as PERSISTENCEKIT_SPEC I-3b
/// requires: a projected read returns only the named columns, and an unprojected
/// read returns the whole row. With `fullReadRaises` set, the unprojected read
/// raises on an undecodable cell, which a projected read that does not name that
/// cell never reaches.
private final class ProjectingBackingStore: RowStore, @unchecked Sendable {
    private let stored: [String: TypedValue]
    private let fullReadRaises: Bool
    private let lock = NSLock()
    private var fullReads = 0
    private var projectedReads: [[String]] = []

    init(stored: [String: TypedValue], fullReadRaises: Bool) {
        self.stored = stored
        self.fullReadRaises = fullReadRaises
    }

    /// Unprojected reads served so far.
    var fullReadCount: Int { lock.withLock { fullReads } }

    /// The column list of each projected read, in order.
    var projections: [[String]] { lock.withLock { projectedReads } }

    func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        RowHandle(table: table, key: UUID())
    }
    func upsert(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
        RowHandle(table: table, key: UUID())
    }
    func update(table: String, values: [String: TypedValue], where: StoragePredicate) async throws -> Int { 0 }
    func delete(table: String, where: StoragePredicate) async throws -> Int { 0 }
    func query(
        table: String, where predicate: StoragePredicate?,
        orderBy: [OrderClause], limit: Int?, offset: Int?
    ) async throws -> [StorageRow] {
        try await query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset, columns: nil)
    }
    func query(
        table: String, where predicate: StoragePredicate?,
        orderBy: [OrderClause], limit: Int?, offset: Int?, columns: [String]?
    ) async throws -> [StorageRow] {
        guard let columns else {
            let raises = lock.withLock { () -> Bool in
                fullReads += 1
                return fullReadRaises
            }
            if raises {
                throw StorageError.corruptStoredValue(table: table, column: "content", storedText: "unreadable")
            }
            return [StorageRow(values: stored)]
        }
        lock.withLock { projectedReads.append(columns) }
        return [StorageRow(values: stored.filter { columns.contains($0.key) })]
    }
    func count(table: String, where predicate: StoragePredicate?) async throws -> Int { 1 }
}

@Suite("CachingRowStore forwards the strict projection")
struct CachingRowStoreProjectionTests {

    private let enabled = EstateCacheConfig(enabled: true, ceilingBytes: 1 << 20, sensitivityThreshold: 0)

    /// A projected strict read reaches the backing store with its column list
    /// unchanged and returns the backing store's narrowed row. The backing store's
    /// unprojected read raises here, so a read that fell back to the full read
    /// would fail rather than pass.
    @Test func projectionStrictReadIsForwardedToTheBackingStore() async throws {
        let id = UUID()
        let backing = ProjectingBackingStore(
            stored: ["id": .uuid(id), "content": .text("big")], fullReadRaises: true)
        let cached = CachingRowStore(backing: backing, config: enabled)
        let rows = try await cached.query(
            table: "things", where: nil, orderBy: [], limit: nil, offset: nil, columns: ["id"])
        #expect(backing.projections == [["id"]], "the column list reaches the backing store unchanged")
        #expect(backing.fullReadCount == 0, "no unprojected read stands in for the projected one")
        #expect(rows.count == 1)
        let row = try #require(rows.first)
        #expect(Set(row.values.keys) == ["id"], "the backing store's narrowed row is returned")
    }

    /// A narrowed row is never admitted to the hot tier. After a projected read of
    /// a key, an unprojected read of the same key misses the cache and returns the
    /// whole row.
    @Test func projectionReadNeverAdmitsANarrowedRow() async throws {
        let id = UUID()
        let backing = ProjectingBackingStore(
            stored: ["id": .uuid(id), "content": .text("big")], fullReadRaises: false)
        let cached = CachingRowStore(backing: backing, config: enabled)
        let byKey: StoragePredicate = .eq(Column(table: "things", name: "id"), .uuid(id))

        let narrowed = try await cached.query(
            table: "things", where: byKey, orderBy: [], limit: nil, offset: nil, columns: ["id"])
        let narrowedRow = try #require(narrowed.first)
        #expect(Set(narrowedRow.values.keys) == ["id"], "the projected read returns only the named column")

        let whole = try await cached.query(table: "things", where: byKey)
        let wholeRow = try #require(whole.first)
        #expect(Set(wholeRow.values.keys) == ["id", "content"], "the unprojected read returns the whole row")
        #expect(backing.projections == [["id"]])
        #expect(backing.fullReadCount == 1, "the unprojected read reached the backing store: nothing was admitted")
    }
}
