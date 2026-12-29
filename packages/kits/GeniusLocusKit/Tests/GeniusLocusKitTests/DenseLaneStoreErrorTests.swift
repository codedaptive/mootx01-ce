// DenseLaneStoreErrorTests.swift
// §6 dense float lane storeError force-proof: status, counters and no fake vectorDense evidence.
// Design notes for the dense-lane suites: DenseLaneStatusTests.swift.

import Testing
import Foundation
import LocusKit
@testable import CorpusKit
import PersistenceKit
import PersistenceKitInMemory
import IntellectusLib
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

// MARK: - §6 storeError force-proof

/// Full-chain proof for the storeError path.
///
/// Uses the `_testForceFloatStoreError(_:)` seam (internal API, accessible via
/// `@testable import CorpusKit`) to force the storeError outcome on the next
/// `floatNearest` call. Asserts the complete chain:
///  1. `denseLaneStatus == "dark:storeError"`
///  2. The query survives — hits are present from locus/BM25/Hamming lanes.
///  3. No fake `.vectorDense` evidence appears on any hit.
@Suite("§6 DenseLaneStatus — storeError force-proof", .serialized)
struct DenseLaneStoreErrorTests {

    /// Captures a drawer, registers a float-capable corpus, indexes the drawer,
    /// then forces a storeError on the next floatNearest call and runs UnionBest recall.
    @Test("storeError: denseLaneStatus dark:storeError, query survives, no fake vectorDense evidence")
    func storeErrorFullChain() async throws {
        try await withIntellectusLock {
            // Capturing sink: the chain sentence is status + COUNTER + no fake
            // evidence — the counter assertion is part of the contract, not an
            // optional extra (gate-2 round-2 scoring).
            let sink = CapturingSink()
            Intellectus.install(sink: sink)
            Intellectus.setEnabled(true)
            defer {
                Intellectus.setEnabled(false)
                Intellectus.install(sink: NoOpSink.shared)
            }

            let kit = GeniusLocusKit()
            let owner = OwnerCredentials(ownerIdentifier: "dense-lane-store-error-owner")
            let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
            let storage = InMemoryStorage(configuration: config)
            _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
            let handle = try await kit.open(storage: storage, owner: owner, now: fixedReferenceTime)

            // Capture a drawer so locus/BM25/Hamming lanes have content to return.
            let frame = CaptureFrame(
                content: "store error chain test content photosynthesis recall",
                channel: .typed,
                room: "store-error-tests",
                latticeAnchor: .udc("000"),
                addedBy: "store-error-tests",
                embeddingModelID: "test-model-v1"
            )
            let drawer = try await kit.capture(handle, frame, now: fixedReferenceTime)

            // Build a corpus with a float-capable provider so embedFloat fires.
            let corpus = try await attachedCorpus(
                kit, handle, models: [.lsa(provider: HashFloatProvider(modelID: "test-miniLM-v1"))])
            try await corpus.indexContent(id: drawer.id, now: fixedReferenceTime)
            try await kit.registerCorpus(corpus, for: handle)

            // Force the store error on the NEXT floatNearest call (single-use seam).
            await corpus._testForceFloatStoreError(
                CorpusKitError.storeUnavailable("forced-store-error-for-glk-chain-test")
            )

            let request = GLKRecallRequest(
                frame: RecallFrame(
                    filterChain: [.unconfirmed],
                    hydrationLevel: .structured,
                    ordering: .byEventTimeDesc
                ),
                mode: .unionBest,
                scoring: .rrf,
                limit: 5,
                fallback: .failClosed,
                queryText: "photosynthesis recall store error chain",
                origin: .internal
            )
            let result = try await kit.recall(handle, request, now: fixedReferenceTime)

            // [1] denseLaneStatus carries the expected dark reason.
            #expect(result.denseLaneStatus == "dark:storeError",
                "forced storeError must produce dark:storeError; got '\(result.denseLaneStatus ?? "nil")'")

            // [2] Query survived — at least one hit from other lanes.
            #expect(!result.hits.isEmpty,
                "query must survive storeError and return hits from locus/BM25/Hamming lanes")

            // [3] No fake .vectorDense evidence on any hit: the lane proposed
            // nothing. The `dense` column may still carry a value, because the
            // back-fill reads every row's stored whole-record vector and scores
            // it against the query independently of the lane's search (a column
            // is measured for every row).
            for hit in result.hits {
                #expect(!hit.sources.contains(.vectorDense),
                    "hit \(hit.id) must NOT carry vectorDense evidence after storeError; sources: \(hit.sources)")
            }

            // [4] COUNTERS — the dark counter at GLK and the store-error counter
            // at CorpusKit both emit (status + counter + no fake evidence).
            #expect(sink.count(name: "glk.recall.dense_lane_dark") >= 1,
                "glk.recall.dense_lane_dark must emit on storeError")
            #expect(sink.count(name: "corpus.float_lane.store_error") >= 1,
                "corpus.float_lane.store_error must emit on forced store error")
        }
    }
}
