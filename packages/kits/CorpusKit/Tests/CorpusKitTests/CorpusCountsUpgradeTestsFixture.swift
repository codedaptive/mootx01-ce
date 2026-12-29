// CorpusCountsUpgradeTestsFixture.swift
//
// Contract tests for the owner-only retired-counts upgrade on
// CorpusProviderCountsStore: inspectRetiredLegacyCounts() and
// deleteRetiredLegacyCounts().
//
// Stock retired frames are the codec-1 counts layouts (format byte 1) for the
// exact identities random-indexing-v1@1.0.0 (magic RICT) and lsa-v1@1.0.0
// (magic LSAC). Tests/SharedVectors/retired_counts_upgrade_vectors.json carries
// those frames with the negative and boundary frames, and records the source
// they were transcribed from. The Rust port reads the same file.
//
// Behaviour pinned here:
//   - inspect writes nothing. Each counts row is classified. An eligible row
//     (owned identity, stock codec-1 frame, no references) reports wouldDelete.
//   - delete classifies again inside one serializable transaction. It counts ALL
//     references for the exact key, including rows whose non-key fields are out of
//     domain, and deletes only the counts row when no reference exists.
//   - After the delete it verifies that exactly one row was affected and that the
//     row is gone.
//   - Any operation error is fatal and surfaces as CorpusKitError.storeUnavailable.
//     The counts row survives, because the transaction rolls back.
//   - No other table is touched: references, vocabulary, term rows and basis rows.
//
// A reason of null in the fixture means the frozen contract does not pin it. For
// those vectors the tests assert classification and action only.

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import Testing

@testable import CorpusKit
import CorpusKitTestSupport

// MARK: - Fixture-driven contract

@Suite("CorpusCountsUpgrade fixture", .serialized, .scratchDirectory)
struct CorpusCountsUpgradeTestsFixture {

    @Test("the shared fixture loads with its schema, vector count and unique names")
    func fixtureLoads() throws {
        let fixture = try Self.loadRetiredCountsFixture()
        #expect(fixture.schema == "retired_counts_upgrade_vectors.v1")
        #expect(fixture.vectors.count == 38)
        #expect(Set(fixture.vectors.map(\.name)).count == fixture.vectors.count)
    }

    @Test("inspect classifies each fixture vector to the frozen contract and writes nothing",
          arguments: retiredCountsVectors)
    func inspectMatchesFixture(_ vector: RetiredCountsFixtureVector) async throws {
        let storage = try await Self.openEstate(.sqlite, label: "inspect")
        defer { Task { await storage.close() } }
        let store = CorpusProviderCountsStore(storage: storage)
        let blob = try Self.hexData(vector.countsHex)
        try await Self.seedCounts(store, storage.rowStore, model: vector.modelId,
                             version: vector.modelVersion, bytes: blob)
        let before = try await Self.snapshot(storage.rowStore, table: "corpus_provider_counts")

        let report = try await store.inspectRetiredLegacyCounts()

        try #require(report.observations.count == 1)
        try Self.expectObservation(report.observations[0], vector: vector, bytes: blob,
                              referenceCount: 0, basisRowCount: 0)
        let after = try await Self.snapshot(storage.rowStore, table: "corpus_provider_counts")
        #expect(after == before, "\(vector.name): inspect must not write")
    }

    @Test("delete removes exactly the owned retired frames and leaves every other row byte-identical",
          arguments: retiredCountsVectors)
    func deleteMatchesFixture(_ vector: RetiredCountsFixtureVector) async throws {
        let storage = try await Self.openEstate(.sqlite, label: "delete")
        defer { Task { await storage.close() } }
        let store = CorpusProviderCountsStore(storage: storage)
        let blob = try Self.hexData(vector.countsHex)
        try await Self.seedCounts(store, storage.rowStore, model: vector.modelId,
                             version: vector.modelVersion, bytes: blob)
        let inspectAction = try Self.parseAction(vector.action)
        let expectedAction: CorpusCountsUpgradeAction = inspectAction == .wouldDelete ? .deleted : inspectAction

        let report = try await store.deleteRetiredLegacyCounts()

        try #require(report.observations.count == 1)
        #expect(report.observations[0].action == expectedAction, "\(vector.name): delete action")
        let remaining = try await Self.countsBlobs(storage.rowStore, model: vector.modelId,
                                              version: vector.modelVersion)
        if expectedAction == .deleted {
            #expect(remaining.isEmpty, "\(vector.name): an eligible row must be gone")
            let again = try await store.deleteRetiredLegacyCounts()
            let deletedAgain = again.observations.filter { $0.action == .deleted }
            #expect(deletedAgain.isEmpty, "\(vector.name): a repeated delete is a no-op")
        } else {
            #expect(remaining == [blob], "\(vector.name): a preserved row keeps its bytes")
        }
    }
}
