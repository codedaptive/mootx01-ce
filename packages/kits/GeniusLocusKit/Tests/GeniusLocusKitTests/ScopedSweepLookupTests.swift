// ScopedSweepLookupTests.swift
//
// A sweep scoped with `among` reads the drawers it was given and nothing else:
// `missingDrawerChanges` reports `scanned` as the drawer rows it read, so a
// scoped sweep of k drawers in an estate of N must report k (not N), find
// exactly the scoped drawers that are missing, and leave the unscoped sweep's
// whole-estate behaviour as it was.
//
// Rust twin: scoped_sweep_lookup_tests.rs (GLK).

import Testing
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import GeniusLocusKitTestSupport
@testable import CorpusKit
@testable import GeniusLocusKit

@Suite("scoped sweep: by-ID lookup, never an estate walk")
struct ScopedSweepLookupTests {

    private static let writeInstant = Date(timeIntervalSince1970: 1_800_000_000)

    private func frame(_ content: String) -> CaptureFrame {
        CaptureFrame(
            content: content, channel: .typed, room: "scoped-sweep-lookup",
            latticeAnchor: .udc("000"), addedBy: "scoped-sweep-lookup-tests",
            embeddingModelID: "test-model-v1")
    }

    private func ids(_ changes: [(change: CorpusContentChange, cursor: String?, writeInstant: Date)]) -> Set<String> {
        Set(changes.compactMap { entry -> String? in
            if case let .upsert(id, _, _) = entry.change { return id }
            return nil
        })
    }

    // slow: provisions and drains a real Corpus to establish the indexed scoped drawer.
    @Test
    func aScopedSweepOfKDrawersReadsKRowsAndFindsExactlyTheMissingOnes() async throws {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let handle = try await kit.provision(
            newDatabase: try await newEstateDatabase(storage),
            storage: storage, owner: OwnerCredentials(ownerIdentifier: "scoped-sweep-lookup-tests"),
            params: EstateProvisionParams(
                estateName: "Scoped Sweep Lookup Estate", kind: .glk,
                zoomWindowLow: 1, zoomWindowHigh: 10, frameworkProfile: "KnowledgeWork", syncMode: .none, lifetime: .ephemeral),
            embeddingModels: [.deterministic], now: fixedReferenceTime)
        defer { Task { try? await kit.close(handle) } }

        // Six drawers keep the three-ID scope at [2..<5] strictly inside the estate,
        // with unscoped rows on both sides; none is indexed or queued yet.
        let n = 6
        let written = try await kit.captureBatch(
            handle, (0..<n).map { frame("Scoped sweep drawer number \($0) about alloy batch \($0 * 7).") }, now: Self.writeInstant)
        let all = Set(written.map(\.id))
        let sorted = written.map(\.id).sorted()
        // Three scoped drawers, plus one ID that names no drawer at all.
        let scope = Set(sorted[2...4])
        let absent = UUID().uuidString.lowercased()

        // Index one scoped drawer so the sweep must skip it by its index state.
        let indexed = sorted[3]
        _ = try await kit.reindexMissing(
            handle: handle, now: Date(), retrainTail: false, among: [indexed])
        let corpus = try #require(await kit.corpusKits[handle])
        let estate = try await kit.estate(for: handle)

        let scoped = try await kit.missingDrawerChanges(
            corpus: corpus, estate: estate, among: scope.union([absent]), now: Self.writeInstant)
        #expect(scoped.scanned == scope.count, "reads the k scoped rows, not the \(n)-drawer estate")
        #expect(ids(scoped.changes) == scope.subtracting([indexed]),
            "finds exactly the scoped drawers that are missing")

        // The unscoped sweep still walks the whole estate.
        let unscoped = try await kit.missingDrawerChanges(corpus: corpus, estate: estate, among: nil, now: Self.writeInstant)
        #expect(scoped.indexedCount == unscoped.indexedCount, "both paths report the same indexed total")
        #expect(unscoped.scanned >= n)
        #expect(all.subtracting([indexed]).isSubset(of: ids(unscoped.changes)))
        #expect(!ids(unscoped.changes).contains(indexed))
    }
}
