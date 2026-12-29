// PreciseRecallTraceTests.swift
// Over 150 lines: one test and the long comment on its trace-budget fixture; the small-files rule starts a new test file past 300 lines.
//
// CK-PR-7 (trace budget) on a SQLite-backed GeniusLocusKit estate: it records
// the request the PreciseRecall recipe hands GLK and reads the recall_trace
// table back through a freshly-constructed DrawerStore over the same storage.
// The recipe's ranking and manifest tests run on recorded pools in the unit
// target's PreciseRecallTests+Ranking and +Manifest extensions.

import Testing
import Foundation
import Synchronization
import GeniusLocusKit
import LocusKit
import CorpusKit
@testable import SynapseKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
@testable import CognitionKit
import CognitionKitTestSupport

@Suite("PreciseRecallTraceTests")
struct PreciseRecallTraceTests {

    /// Capture-order anchor of the trace-budget estate.
    private static let now = Date(timeIntervalSinceReferenceDate: 1_000_000)

    // CK-PR-7: the trace budget is the final limit, not the coarse pool.
    //
    // A PreciseRecall with pool=50 and limit=3 hands GLK one internal-origin
    // request whose scan width is the pool (50) and whose `traceLimit` is the
    // final limit (3). The RecallDirector writes trace rows only for an
    // external-origin request (RecallDirector.swift, the `origin == .external`
    // branch and the B-10a note in the locus lane), so this internal recall
    // writes none; `traceLimit = limit` is what bounds the rows an external
    // door would write to the rows the caller receives, not the pool.
    //
    // The recipe runs through its read seam with every read it makes forwarded
    // to the live estate, and the request it sends is recorded. The estate is
    // SQLite-backed, the real persistent store for recall_trace rows, seeded
    // with 15 drawers so the pool (50) exceeds the estate size (15), which
    // exceeds the final limit (3). A second DrawerStore over the same SQLite
    // Storage reads the trace table independently of the live estate.
    @Test("precise-recall trace rows are capped to the final limit, not the pool")
    func traceRowsCappedToFinalLimit() async throws {
        try await withSharedCognitionLock {
            // Unique SQLite file per run — parallel test execution safe.
            let dir = FileManager.default.temporaryDirectory
            let url = dir.appendingPathComponent(
                "cognitionkit-precise-trace-\(UUID().uuidString).sqlite")
            defer {
                // Remove SQLite file and WAL/SHM sidecars created by the test.
                try? FileManager.default.removeItem(at: url)
                try? FileManager.default.removeItem(
                    at: URL(fileURLWithPath: url.path + "-wal"))
                try? FileManager.default.removeItem(
                    at: URL(fileURLWithPath: url.path + "-shm"))
            }

            // Open a SQLite-backed estate via GeniusLocusKit so the real
            // recall_trace INSERT path runs (InMemory also writes to the table,
            // but the second-DrawerStore read pattern works for both).
            let estateID = UUID()
            let config = EstateConfiguration(estateID: estateID, backend: .sqlite(url: url))
            let storage = try SQLiteStorage(configuration: config)
            let kit = GeniusLocusKit()
            // In-memory identity key store so this file-backed estate's signing
            // key stays out of the Keychain. The defer
            // above deletes the .sqlite file but cannot dispose Keychain items, so
            // the default store would orphan one entry per run.
            let handle = try await kit.open(
                storage: storage,
                owner: OwnerCredentials(ownerIdentifier: "precise-trace-test"),
                identityKeyStore: InMemoryEstateIdentityKeyStore(), now: Self.now)

            // Attached corpus over the estate's own storage + vector store: the
            // .unionBest coarse grab has real BM25 and vector candidates across
            // the 15-drawer estate.
            let estate = try await LocusKit.Estate.open(
                storage: storage,
                owner: OwnerCredentials(ownerIdentifier: "precise-trace-test"),
                identityKeyStore: InMemoryEstateIdentityKeyStore(), now: Self.now)
            let corpus = try await CorpusContentEngine(
                storage: storage,
                configuration: CorpusContentConfiguration(mode: .attached, indexUnit: .wholeContent),
                source: LocusDrawerCorpusContentSource(estate: estate), models: [.default])
            let vsStorage = InMemoryStorage(
                configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
            try await vsStorage.migrate(to: VectorStore.schemaDeclaration)
            let vectorStore = VectorStore(storage: vsStorage)
            let modelID = await corpus.modelID
            let now = Date(timeIntervalSinceReferenceDate: 2_000_000)

            // Capture 15 drawers with unique content. Pool = 50 >> estate size
            // (15) >> final limit (3), so the pool and the trace budget differ.
            let sentences = (0..<15).map { i in
                "the quarterly report for region \(i) showed revenue of \(i * 10) million"
            }
            for (index, content) in sentences.enumerated() {
                let frame = CaptureFrame(
                    content: content,
                    channel: .typed,
                    room: "trace-test",
                    latticeAnchor: .udc("000"),
                    addedBy: "tester",
                    embeddingModelID: "test-model-v1")
                let drawer = try await kit.capture(handle, frame, now: Self.now.addingTimeInterval(Double(index)))
                try await corpus.indexContent(id: drawer.id, now: now)
                let engram = try await corpus.embed(content)
                try await vectorStore.addVector(
                    itemID: drawer.id, engram: engram,
                    modelID: modelID, modelVersion: "1.0", filedAt: now)
            }
            try await kit.registerCorpus(corpus, for: handle)
            await kit.registerVectorStore(vectorStore, for: handle)

            // Run PreciseRecall: pool = 50 (>> estate size 15 >> final limit 3).
            // The four reads the recipe makes forward to the live estate; any
            // other read throws (the fake's unscripted refusal). Each request
            // handed to GLK is recorded.
            let finalLimit = 3
            let pool = 50
            let sent = SentRequests()
            let reads = RecipeEstateReadsFake()
            await reads.scriptRecallRequest { handle, request in
                sent.requests.withLock { $0.append(request) }
                return try await kit.recall(handle, request, now: now)
            }
            await reads.scriptProvisionedRecallTuning { try await kit.provisionedRecallTuning(for: $0) }
            await reads.scriptResolveNodeNames { try await kit.resolveNodeNames($0, parentNodeIds: $1) }
            await reads.scriptHydrate { try await kit.hydrate($0, ids: $1) }
            let _ = try await PreciseRecall.run(
                reads: reads, handle: handle,
                query: "quarterly report revenue region",
                filter: .unconfirmed, limit: finalLimit, pool: pool, now: now)

            // The recipe's own contract: one internal-origin request scanning
            // the pool, with the trace budget set to the final limit.
            let requests = sent.requests.withLock { $0 }
            #expect(requests.count == 1, "precise recall makes one GLK recall, got \(requests.count)")
            let request = try #require(requests.first)
            #expect(request.traceLimit == finalLimit,
                    "traceLimit must be the final limit \(finalLimit), got \(String(describing: request.traceLimit))")
            #expect(request.limit == pool, "the scan width must be the pool \(pool), got \(request.limit)")
            #expect(request.origin == .internal, "a recipe request stays internal (B-10a)")

            // Read trace rows via a fresh DrawerStore over the same storage —
            // independent of the live estate, no testable-import required.
            // `recallTraceSince(.distantPast)` returns ALL trace rows written
            // since time began (the table was empty before this test run).
            let reader = try await DrawerStore(storage: storage, now: Self.now)
            let traces = try await reader.recallTraceSince(.distantPast)

            // An internal-origin recall writes no trace rows, so the table holds
            // none here; the bound below holds for any recall carrying
            // `traceLimit = limit` (3), whatever the pool (50) or estate (15) size.
            #expect(
                traces.count <= finalLimit,
                "precise-recall trace rows must be ≤ final limit \(finalLimit), got \(traces.count)")
        }
    }
}
