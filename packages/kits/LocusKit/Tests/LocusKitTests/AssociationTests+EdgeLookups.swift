import Foundation
import Testing
@testable import LocusKit

extension AssociationTests {
    // MARK: - Edge index resolution (associationsFrom / associationsTo)

    /// `associationsFrom(wing:room:)` filters to the requested source
    /// endpoint and orders by `filedAt` ascending, resolving through
    /// `idx_associations_source`.
    @Test("associationsFrom(wing:room:) filters by source and orders by filedAt ASC")
    func associationsFromSource() async throws {
        let (store, url) = try await makeStore()
        try await store.addAssociation(sampleAssociation(id: "a-late", sourceWing: "w", sourceRoom: "r", filedAt: t(300)))
        try await store.addAssociation(sampleAssociation(id: "a-early", sourceWing: "w", sourceRoom: "r", filedAt: t(100)))
        try await store.addAssociation(sampleAssociation(id: "a-mid", sourceWing: "w", sourceRoom: "r", filedAt: t(200)))
        try await store.addAssociation(sampleAssociation(id: "a-other", sourceWing: "w", sourceRoom: "other", filedAt: t(150)))

        let here = try await store.associationsFrom(wing: "w", room: "r")
        let other = try await store.associationsFrom(wing: "w", room: "other")
        #expect(here.map(\.id) == ["a-early", "a-mid", "a-late"])
        #expect(other.map(\.id) == ["a-other"])
    }

    /// `associationsTo(wing:room:)` resolves the target endpoint through
    /// `idx_associations_target`.
    @Test("associationsTo(wing:room:) filters by target endpoint")
    func associationsToTarget() async throws {
        let (store, url) = try await makeStore()
        try await store.addAssociation(sampleAssociation(id: "a1", targetWing: "tw", targetRoom: "tr", filedAt: t(100)))
        try await store.addAssociation(sampleAssociation(id: "a2", targetWing: "tw", targetRoom: "tr", filedAt: t(200)))
        try await store.addAssociation(sampleAssociation(id: "a3", targetWing: "tw", targetRoom: "elsewhere", filedAt: t(150)))

        let toTr = try await store.associationsTo(wing: "tw", room: "tr")
        #expect(toTr.map(\.id) == ["a1", "a2"])
        #expect(try await store.associationsTo(wing: "tw", room: "elsewhere").map(\.id) == ["a3"])
    }

    /// A tombstoned association is excluded from the edge-lookup queries
    /// (they filter `tombstonedAt IS NULL`), but is still fetchable by id.
    @Test("edge lookups exclude tombstoned rows; getAssociation still finds them")
    func tombstonedExcludedFromEdgeLookups() async throws {
        let (store, url) = try await makeStore()
        let live = sampleAssociation(id: "a-live", sourceWing: "w", sourceRoom: "r", filedAt: t(100))
        let dead = sampleAssociation(id: "a-dead", sourceWing: "w", sourceRoom: "r", filedAt: t(200))
        let tombstoned = Association(
            id: dead.id, sourceWing: dead.sourceWing, sourceRoom: dead.sourceRoom,
            targetWing: dead.targetWing, targetRoom: dead.targetRoom,
            label: dead.label, latticeAnchor: dead.latticeAnchor,
            addedBy: dead.addedBy, filedAt: dead.filedAt,
            tombstonedAt: t(250), removedByBatch: "batch-1"
        )
        try await store.addAssociation(live)
        try await store.addAssociation(tombstoned)
        #expect(try await store.associationsFrom(wing: "w", room: "r").map(\.id) == ["a-live"])
        // Fetchable by id regardless of tombstone.
        #expect(try await store.getAssociation(id: "a-dead") == tombstoned)
    }

    // MARK: - Miss

    @Test("getAssociation returns nil for a missing id")
    func getMiss() async throws {
        let (store, url) = try await makeStore()
        #expect(try await store.getAssociation(id: "no-such-association") == nil)
    }
}
