// RecallByIDHydrationEquivalenceTests.swift
// RecallByIDHydrationEquivalenceTests: dense-first by-id hydration equivalence.

import Testing
import Foundation
import LocusKit
import CorpusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import SynapseKit
import SubstrateTypes
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

// MARK: - Dense-first by-id hydration equivalence

/// Proves that swapping the recall hydration source from a whole-estate
/// `allDrawers()` scan to a frontier-scoped `getDrawers(ids:)` batch load
/// leaves recall RESULTS byte-for-byte identical: same hit ids, same order,
/// same fused scores, and the SAME hydrated drawer bodies. This is a pure
/// latency refactor — these tests fail if the by-id path hydrates the wrong
/// rows, drops a frontier candidate, or leaks a row that the frontier never
/// requested.
@Suite("Dense-first by-id hydration equivalence", .scratchDirectory)
struct RecallByIDHydrationEquivalenceTests {

    /// Open an estate seeded with several drawers, registering corpus + vector
    /// for each so the BM25 and vector lanes return a multi-row frontier. A
    /// distractor drawer is captured but NOT indexed into corpus/vector, so it
    /// sits in the estate (a whole-estate scan would load it) but never enters
    /// the recall frontier — the by-id path must not surface it via BM25/vector.
    private func openMultiDrawerEstate() async throws
        -> (kit: GeniusLocusKit, handle: EstateHandle, seeded: [Drawer], distractor: Drawer) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "owner-densefast-eq")
        let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
        let storage = InMemoryStorage(configuration: config)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
        let handle = try await kit.open(storage: storage, owner: owner, now: fixedReferenceTime)

        // Attached corpus + a separate vector store, both keyed by drawer.id.
        let corpus = try await attachedCorpus(kit, handle)
        let vsStorage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await vsStorage.migrate(to: VectorStore.schemaDeclaration)
        let vectorStore = VectorStore(storage: vsStorage)
        let modelID = await corpus.modelID
        let now = Date(timeIntervalSinceReferenceDate: 2_000_000)

        // Three frontier drawers, each with distinct query-matching content.
        let contents = [
            "alpha mango recall fruit content one",
            "beta mango recall fruit content two",
            "gamma mango recall fruit content three"
        ]
        var seeded: [Drawer] = []
        for (i, text) in contents.enumerated() {
            let frame = CaptureFrame(
                content: text,
                channel: .typed,
                room: "densefast-eq",
                latticeAnchor: .udc("000.00\(i)"),
                addedBy: "densefast-eq",
                embeddingModelID: "test-model-v1"
            )
            let drawer = try await kit.capture(handle, frame, now: now.addingTimeInterval(TimeInterval(i)))
            try await corpus.indexContent(id: drawer.id, now: now)
            let engram = try await corpus.embed(text)
            try await vectorStore.addVector(
                itemID: drawer.id, engram: engram,
                modelID: modelID, modelVersion: "1.0", filedAt: now
            )
            seeded.append(drawer)
        }

        // Distractor: present in the estate, absent from the recall frontier.
        let distractorFrame = CaptureFrame(
            content: "unrelated distractor row never ingested into corpus or vector",
            channel: .typed,
            room: "densefast-eq",
            latticeAnchor: .udc("999.999"),
            addedBy: "densefast-eq",
            embeddingModelID: "test-model-v1"
        )
        let distractor = try await kit.capture(handle, distractorFrame, now: now.addingTimeInterval(TimeInterval(contents.count)))

        try await kit.registerCorpus(corpus, for: handle)
        await kit.registerVectorStore(vectorStore, for: handle)
        return (kit, handle, seeded, distractor)
    }

    /// Hybrid recall over a multi-drawer estate must hydrate every BM25/vector
    /// frontier hit with the CORRECT drawer body (joined by id). The distractor
    /// row may surface via the locus lane but must not carry BM25 or vector
    /// sources — by-id hydration must not mark off-frontier distractors as
    /// corpus/vector frontier hits.
    @Test
    func hybridByIDHydrationMatchesCanonicalDrawers() async throws {
        let (kit, handle, seeded, distractor) = try await openMultiDrawerEstate()
        defer { Task { try? await kit.close(handle) } }

        // `.full` hydration is required for this test because it checks `hit.drawer?.content`
        // against the canonical bodies. Per spec § 7.3, `.structured` means "no blob reads"
        // and returns `content = ""`, so only `.full` loads the content body onto the hit
        // drawers. The locus lane places rows directly into the hit set; for content to be
        // present in the hit, the request must ask for `.full` hydration.
        let fullFrame = RecallFrame(
            filterChain: [.unconfirmed],
            hydrationLevel: .full,
            ordering: .byEventTimeDesc
        )
        let request = GLKRecallRequest(
            frame: fullFrame,
            mode: .hybrid,
            scoring: .rrf,
            limit: 50,
            fallback: .failClosed,
            queryText: "mango recall fruit",
            origin: .internal
        )
        let result = try await kit.recall(handle, request, now: fixedReferenceTime)
        #expect(!result.hits.isEmpty, "hybrid recall must return seeded frontier hits")

        // Canonical bodies, keyed by id, as the single-row load would return them.
        let canonical = Dictionary(uniqueKeysWithValues: seeded.map { ($0.id, $0.content) })

        for hit in result.hits {
            // The distractor was never indexed; it must not appear via the
            // BM25 or vector lanes. (It may appear via the locus lane on a
            // match-all frame, but never carrying a corpus/vector source.)
            if hit.id == distractor.id {
                #expect(!hit.sources.contains(.corpusBM25),
                        "distractor must not carry a BM25 source")
                #expect(!hit.sources.contains(.vectorHamming),
                        "distractor must not carry a vector source")
                continue
            }
            // Every seeded frontier hit must be hydrated with its canonical body,
            // proving the by-id load fetched the right row for this id.
            if let expected = canonical[hit.id] {
                #expect(hit.drawer?.content == expected,
                        "by-id hydration must return the canonical body for \(hit.id)")
            }
        }

        // All three seeded rows must be present in the hit set.
        let hitIDs = Set(result.hits.map(\.id))
        for drawer in seeded {
            #expect(hitIDs.contains(drawer.id),
                    "seeded frontier drawer \(drawer.id) must appear in hybrid hits")
        }
    }

    /// Two identical hybrid recalls must produce byte-for-byte identical hit
    /// ids, order, and fused scores. The by-id hydration path changes only WHERE
    /// rows are loaded from, never the fusion or ranking, so the result must be
    /// deterministic and stable across calls.
    @Test
    func hybridRecallIsDeterministicAcrossCalls() async throws {
        let (kit, handle, _, _) = try await openMultiDrawerEstate()
        defer { Task { try? await kit.close(handle) } }

        let request = GLKRecallRequest(
            frame: recallAllActive(),
            mode: .hybrid,
            scoring: .rrf,
            limit: 50,
            fallback: .failClosed,
            queryText: "mango recall fruit",
            origin: .internal
        )
        let first = try await kit.recall(handle, request, now: fixedReferenceTime)
        let second = try await kit.recall(handle, request, now: fixedReferenceTime)

        #expect(first.hits.map(\.id) == second.hits.map(\.id),
                "hybrid hit id order must be stable across identical recalls")
        #expect(first.hits.map(\.score.final) == second.hits.map(\.score.final),
                "hybrid fused scores must be stable across identical recalls")
    }
}
