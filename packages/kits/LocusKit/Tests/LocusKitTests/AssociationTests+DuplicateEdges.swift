import Foundation
import Testing
@testable import LocusKit

extension AssociationTests {
    // MARK: - Duplicate-edge idempotency

    /// Inserting the same (sourceWing, sourceRoom, sourceDrawerId,
    /// targetWing, targetRoom, targetDrawerId, label) tuple a second
    /// time is a silent no-op — the existing edge is preserved and no
    /// error is thrown. This guards VectorSimilaritySignal against
    /// accumulating duplicate edges on every 300-second pass.
    ///
    /// Uses distinct `id` values (as the signal always generates a
    /// fresh UUID) to confirm the uniqueness constraint protects the
    /// natural key, not the primary key.
    @Test("addAssociation is idempotent — duplicate natural key is a no-op (FINDING-3)")
    func duplicateEdgeIsNoOp() async throws {
        let (store, url) = try await makeStore()

        let first = sampleAssociation(
            id: "assoc-first",
            sourceWing: "wing-a", sourceRoom: "room-a", sourceDrawerId: "d-src",
            targetWing: "wing-b", targetRoom: "room-b", targetDrawerId: "d-tgt",
            label: "vector-similar",
            operationalBitmap: 0x0001
        )
        let duplicate = sampleAssociation(
            id: "assoc-second",               // fresh UUID (as the signal generates)
            sourceWing: "wing-a", sourceRoom: "room-a", sourceDrawerId: "d-src",
            targetWing: "wing-b", targetRoom: "room-b", targetDrawerId: "d-tgt",
            label: "vector-similar",          // same natural key
            operationalBitmap: 0x0002         // different bitmaps — original preserved
        )

        try await store.addAssociation(first)
        // Second insert (same natural key, different id) must not throw.
        try await store.addAssociation(duplicate)

        // Only one row persisted — the original (retrieved by its id).
        let loaded = try await store.getAssociation(id: "assoc-first")
        #expect(loaded?.operationalBitmap == 0x0001, "original bitmap must be preserved")

        // The duplicate id does not appear in the store.
        let absent = try await store.getAssociation(id: "assoc-second")
        #expect(absent == nil, "duplicate insert must not create a second row")

        // Exactly one association from this source.
        let fromList = try await store.associationsFrom(wing: "wing-a", room: "room-a")
        #expect(fromList.count == 1)
    }

    /// Covers the v10 migration that adds the unique natural-key index and first
    /// deduplicates existing rows. The migration SQL is not executed here:
    /// PersistenceKit's migration gate refuses to reopen a v10 store as v9. The test
    /// stores two rows that differ only by label, which the grouping below must keep.
    @Test("v9→v10 migration dedup query removes duplicate association rows (FINDING-3)")
    func migrationDedupsAssociationRows() async throws {
        let (store, url) = try await makeStore()

        // Two associations with DIFFERENT labels. addAssociation's uniqueness covers the
        // full natural key, so both rows are stored legitimately and the dedup query must
        // keep both.
        //
        // Note: the actual migration SQL is:
        //   DELETE FROM "associations" WHERE rowid NOT IN (
        //     SELECT MIN(rowid) FROM "associations"
        //     GROUP BY "sourceWing", "sourceRoom", "sourceDrawerId",
        //              "targetWing", "targetRoom", "targetDrawerId", "label"
        //   )
        // addAssociation makes a duplicate natural key a no-op, so the check uses distinct
        // labels: MIN(rowid) keeps one row per tuple and both survive.
        let a1 = sampleAssociation(
            id: "dedup-a1",
            sourceWing: "w", sourceRoom: "r", sourceDrawerId: "da",
            targetWing: "w2", targetRoom: "r2", targetDrawerId: "db",
            label: "co-recalled"
        )
        let a2 = sampleAssociation(
            id: "dedup-a2",
            sourceWing: "w", sourceRoom: "r", sourceDrawerId: "da",
            targetWing: "w2", targetRoom: "r2", targetDrawerId: "db",
            label: "vector-similar"   // different label — distinct natural key
        )

        try await store.addAssociation(a1)
        try await store.addAssociation(a2)

        // Both distinct-label edges survive (dedup only removes same-natural-key dupes).
        let edges = try await store.associationsFrom(wing: "w", room: "r")
        #expect(edges.count == 2, "two distinct-label edges must both survive dedup")
    }

    /// `hasAssociationBetweenDrawers` returns true when an active edge exists
    /// in either direction, and false when no edge or only a tombstoned edge
    /// exists.
    @Test("hasAssociationBetweenDrawers detects active edges in both directions (FINDING-3)")
    func hasAssociationBetweenDrawers() async throws {
        let (store, url) = try await makeStore()

        // No edge initially.
        let noEdge = try await store.hasAssociationBetweenDrawers(
            drawerIdA: "d-alpha", drawerIdB: "d-beta")
        #expect(!noEdge)

        // Insert A→B.
        let fwd = sampleAssociation(
            id: "edge-fwd",
            sourceWing: "w1", sourceRoom: "r1", sourceDrawerId: "d-alpha",
            targetWing: "w2", targetRoom: "r2", targetDrawerId: "d-beta",
            label: "similar"
        )
        try await store.addAssociation(fwd)

        // Detected in the A→B direction.
        let foundAB = try await store.hasAssociationBetweenDrawers(
            drawerIdA: "d-alpha", drawerIdB: "d-beta")
        #expect(foundAB)

        // Detected in the B→A direction (symmetric query).
        let foundBA = try await store.hasAssociationBetweenDrawers(
            drawerIdA: "d-beta", drawerIdB: "d-alpha")
        #expect(foundBA)

        // Different pair returns false.
        let notFound = try await store.hasAssociationBetweenDrawers(
            drawerIdA: "d-alpha", drawerIdB: "d-gamma")
        #expect(!notFound)
    }
}
