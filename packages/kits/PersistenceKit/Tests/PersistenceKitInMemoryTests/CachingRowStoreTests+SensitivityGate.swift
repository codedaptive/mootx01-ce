// CachingRowStoreTests+SensitivityGate.swift
//
// CachingRowStoreTests: the sensitivity gate. The suite and its fixtures are in
// CachingRowStoreTests.swift.

import Testing
import Foundation
import PersistenceKit
import PersistenceKitInMemory

extension CachingRowStoreTests {

    // MARK: — Sensitivity gate

    @Test("Row without provenance column caches normally")
    func noProvenanceColumnAdmitted() async throws {
        let storage = try await makeStorage()
        let caching = makeCaching(backing: storage.rowStore, threshold: 0)
        let id = UUID()

        // No provenance key in values → absent → admitted
        _ = try await storage.rowStore.insert(
            table: "things", values: ["id": .uuid(id), "name": .text("x")]
        )
        let p = idPredicate(id)

        _ = try await caching.query(table: "things", where: p)
        _ = try await storage.rowStore.delete(table: "things", where: p)
        let hit = try await caching.query(table: "things", where: p)
        #expect(hit.count == 1, "absent provenance → row is cached")
    }

    @Test("Row with provenance at threshold level is admitted (boundary)")
    func provenanceAtThresholdAdmitted() async throws {
        let storage = try await makeStorage()
        let caching = makeCaching(backing: storage.rowStore, threshold: 1)
        let id = UUID()

        // Level 1 (Elevated) with threshold=1 → admitted (level ≤ threshold)
        _ = try await storage.rowStore.insert(
            table: "things",
            values: ["id": .uuid(id), "name": .text("y"), "provenance": provenance(level: 1)]
        )
        let p = idPredicate(id)

        _ = try await caching.query(table: "things", where: p)
        _ = try await storage.rowStore.delete(table: "things", where: p)
        let hit = try await caching.query(table: "things", where: p)
        #expect(hit.count == 1, "level == threshold → admitted to cache")
    }

    @Test("Row with provenance sensitivity above threshold is not cached")
    func provenanceAboveThresholdRejected() async throws {
        let storage = try await makeStorage()
        // threshold=0 → only Normal (level 0) admitted; Elevated (level 1) rejected
        let caching = makeCaching(backing: storage.rowStore, threshold: 0)
        let id = UUID()

        _ = try await storage.rowStore.insert(
            table: "things",
            values: ["id": .uuid(id), "name": .text("elevated"), "provenance": provenance(level: 1)]
        )
        let p = idPredicate(id)

        _ = try await caching.query(table: "things", where: p)
        _ = try await storage.rowStore.delete(table: "things", where: p)

        // If it was not cached, backing has nothing → returns empty
        let miss = try await caching.query(table: "things", where: p)
        #expect(miss.count == 0, "level > threshold → not cached; backing returns nothing after delete")
    }

    @Test("Row with provenance Secret (level 3) never cached regardless of threshold")
    func provenanceSecretAlwaysRejected() async throws {
        let storage = try await makeStorage()
        // Even at the maximum threshold=2, Secret (level 3) is excluded
        let caching = makeCaching(backing: storage.rowStore, threshold: 2)
        let id = UUID()

        _ = try await storage.rowStore.insert(
            table: "things",
            values: ["id": .uuid(id), "name": .text("secret"), "provenance": provenance(level: 3)]
        )
        let p = idPredicate(id)

        _ = try await caching.query(table: "things", where: p)
        _ = try await storage.rowStore.delete(table: "things", where: p)

        let miss = try await caching.query(table: "things", where: p)
        #expect(miss.count == 0, "Secret always excluded from cache")
    }

    @Test("Unparseable provenance fails closed — row not cached")
    func unparseableProvenanceFailsClosed() async throws {
        let storage = try await makeStorage()
        let caching = makeCaching(backing: storage.rowStore, threshold: 2)
        let id = UUID()

        // .text value for provenance is unparseable as Int64 → fail closed
        _ = try await storage.rowStore.insert(
            table: "things",
            values: ["id": .uuid(id), "name": .text("bad"), "provenance": .text("not-an-int")]
        )
        let p = idPredicate(id)

        _ = try await caching.query(table: "things", where: p)
        _ = try await storage.rowStore.delete(table: "things", where: p)

        let miss = try await caching.query(table: "things", where: p)
        #expect(miss.count == 0, "unparseable provenance → fail closed; row not cached")
    }

    @Test("a level set at bits 4–6 is not the sensitivity field: the row reads as Normal and is admitted")
    func lowBitsOutsideSensitivityFieldReadAsNormal() async throws {
        // The gate reads the classification field at bits 30–35 of the provenance
        // bitmap, not bits [5:4] of the raw value. 3 << 4 = 48 sets only the low bits,
        // which would read as Secret at bits [5:4]; bits 30–35 stay 0 (Normal,
        // ordinal 0), so the row is admitted.
        let storage = try await makeStorage()
        let caching = makeCaching(backing: storage.rowStore, threshold: 2)
        let id = UUID()

        // Secret level at bits [5:4], NOT at bits 30–35
        _ = try await storage.rowStore.insert(
            table: "things",
            values: ["id": .uuid(id), "name": .text("low-bits-level"),
                     "provenance": .int(Int64(3) << 4)]   // 48, bits 30–35 = 0
        )
        let p = idPredicate(id)
        _ = try await caching.query(table: "things", where: p)
        _ = try await storage.rowStore.delete(table: "things", where: p)

        let result = try await caching.query(table: "things", where: p)
        #expect(result.count == 1,
                "bits 30–35 are 0 (Normal) when only bits [5:4] carry a level; row must be admitted")
    }

    @Test("Secret encoded at correct bits 30–35 is always rejected")
    func secretAtCorrectBitsAlwaysRejected() async throws {
        // The gate reads the right bit field. Secret raw = 48;
        // at bits 30–35 that is Int64(48) << 30. Must be rejected at any threshold.
        let storage = try await makeStorage()
        let caching = makeCaching(backing: storage.rowStore, threshold: 2)
        let id = UUID()

        _ = try await storage.rowStore.insert(
            table: "things",
            values: ["id": .uuid(id), "name": .text("secret-at-correct-bits"),
                     "provenance": .int(Int64(48) << 30)]  // Secret at bits 30–35
        )
        let p = idPredicate(id)
        _ = try await caching.query(table: "things", where: p)
        _ = try await storage.rowStore.delete(table: "things", where: p)

        let result = try await caching.query(table: "things", where: p)
        #expect(result.count == 0,
                "Secret encoded at bits 30–35 must never be admitted to the cache")
    }
}
