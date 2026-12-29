// CachingRowStoreGenerationTests.swift
//
// A read that misses the cache records the eviction generation before its
// backing query and admits its row only if no eviction ran meanwhile
// (PERSISTENCEKIT_SPEC B-2a). A read in flight across a block's end-of-block
// eviction, or across a write's eviction, therefore leaves nothing cached: the
// next read goes to the backing store again.

import Testing
import Foundation
import PersistenceKit

/// A one-row backing store whose `query` can be held open until released, and
/// which counts its queries.
private actor HeldBacking {
    var queries = 0
    var holding = false
    var parked: CheckedContinuation<Void, Never>?
    var reached: CheckedContinuation<Void, Never>?

    func hold() { holding = true }
    func enter() async {
        queries += 1
        guard holding else { return }
        holding = false
        reached?.resume(); reached = nil
        await withCheckedContinuation { parked = $0 }
    }
    func waitUntilParked() async {
        if parked != nil { return }
        await withCheckedContinuation { reached = $0 }
    }
    func release() { parked?.resume(); parked = nil }
}

private struct HeldRowStore: RowStore {
    let backing: HeldBacking
    let row: StorageRow

    func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        RowHandle(table: table, key: UUID())
    }
    func upsert(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
        RowHandle(table: table, key: UUID())
    }
    func update(table: String, values: [String: TypedValue], where predicate: StoragePredicate) async throws -> Int { 1 }
    func delete(table: String, where predicate: StoragePredicate) async throws -> Int { 1 }
    func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
               limit: Int?, offset: Int?) async throws -> [StorageRow] {
        await backing.enter()
        return [row]
    }
    func count(table: String, where predicate: StoragePredicate?) async throws -> Int { 1 }
}

/// A backing store whose single-key read returns a row keyed by the predicate's
/// UUID, with a `val` of `payload`. Each read passes through `HeldBacking`, so a
/// test can hold one read in flight.
private struct KeyedHeldRowStore: RowStore {
    let backing: HeldBacking
    let payload: String

    func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        RowHandle(table: table, key: UUID())
    }
    func upsert(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
        RowHandle(table: table, key: UUID())
    }
    func update(table: String, values: [String: TypedValue], where predicate: StoragePredicate) async throws -> Int { 1 }
    func delete(table: String, where predicate: StoragePredicate) async throws -> Int { 1 }
    func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
               limit: Int?, offset: Int?) async throws -> [StorageRow] {
        await backing.enter()
        guard let predicate, case .eq(_, let value) = predicate, case .uuid(let id) = value else {
            return []
        }
        return [StorageRow(values: ["id": .uuid(id), "val": .text(payload)])]
    }
    func count(table: String, where predicate: StoragePredicate?) async throws -> Int { 0 }
}

@Suite("CachingRowStoreGenerationTests", .timeLimit(.minutes(1)))
struct CachingRowStoreGenerationTests {

    private let id = UUID()

    private func make() -> (CachingRowStore, HeldBacking) {
        let backing = HeldBacking()
        let rows = HeldRowStore(backing: backing,
                                row: StorageRow(values: ["id": .uuid(id), "val": .text("a")]))
        let cache = CachingRowStore(backing: rows,
                                    config: EstateCacheConfig(enabled: true, ceilingBytes: 0, sensitivityThreshold: 2))
        return (cache, backing)
    }

    private func read(_ cache: CachingRowStore) async throws {
        _ = try await cache.query(table: "items", where: .eq(Column(table: "items", name: "id"), .uuid(id)),
                                  orderBy: [], limit: 1, offset: nil)
    }

    @Test("a read in flight across invalidateAllPresent admits nothing")
    func readAcrossEvictAllAdmitsNothing() async throws {
        let (cache, backing) = make()
        await backing.hold()
        let inFlight = Task { try await read(cache) }
        await backing.waitUntilParked()
        await cache.invalidateAllPresent()   // a block ends while the read is in flight
        await backing.release()
        try await inFlight.value
        try await read(cache)
        #expect(await backing.queries == 2, "the in-flight row must not have been cached")
    }

    @Test("a read in flight across a write's eviction admits nothing")
    func readAcrossWriteEvictionAdmitsNothing() async throws {
        let (cache, backing) = make()
        await backing.hold()
        let inFlight = Task { try await read(cache) }
        await backing.waitUntilParked()
        _ = try await cache.update(table: "items", values: ["val": .text("b")],
                                   where: .eq(Column(table: "items", name: "id"), .uuid(id)))
        await backing.release()
        try await inFlight.value
        try await read(cache)
        #expect(await backing.queries == 2)
    }

    @Test("a read with no eviction in flight is cached")
    func undisturbedReadIsCached() async throws {
        let (cache, backing) = make()
        try await read(cache)
        try await read(cache)
        #expect(await backing.queries == 1)
    }

    /// Reads row `id` through `cache`, by its single-key predicate.
    private func readRow(_ cache: CachingRowStore, _ id: UUID) async throws {
        _ = try await cache.query(table: "items", where: .eq(Column(table: "items", name: "id"), .uuid(id)),
                                  orderBy: [], limit: 1, offset: nil)
    }

    /// F-6 parity control (PERSISTENCEKIT_SPEC B-13: the generation counts
    /// invalidations only). LRU eviction is not an invalidation, so a read in
    /// flight across an LRU eviction is still admitted. The Rust twin
    /// `lru_eviction_does_not_bump_generation` was red before the Rust fix.
    @Test("LRU eviction does not bump the eviction generation")
    func lruEvictionDoesNotBumpGeneration() async throws {
        let backing = HeldBacking()
        // A row here is about 325 bytes by the hot tier's estimate, so a 700-byte
        // ceiling holds two rows. Admitting a third evicts the least recently used.
        let rows = KeyedHeldRowStore(backing: backing, payload: String(repeating: "x", count: 200))
        let cache = CachingRowStore(backing: rows,
                                    config: EstateCacheConfig(enabled: true, ceilingBytes: 700, sensitivityThreshold: 2))
        let first = UUID(), second = UUID(), third = UUID(), inFlight = UUID()
        try await readRow(cache, first)
        try await readRow(cache, second)

        // The in-flight read records the generation, then parks in its backing query.
        await backing.hold()
        let pending = Task { try await readRow(cache, inFlight) }
        await backing.waitUntilParked()

        // While the read is in flight, a third row evicts `first` by LRU.
        try await readRow(cache, third)
        #expect(await cache.isCached(table: "items", key: first) == false,
                "the LRU eviction ran, so the premise of the test holds")

        await backing.release()
        try await pending.value
        #expect(await cache.isCached(table: "items", key: inFlight),
                "an LRU eviction is not an invalidation: the in-flight row must still be admitted")
    }
}
