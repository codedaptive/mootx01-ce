// RecallDirectorSafetyTests.swift
// RecallDirectorSafetyTests: tombstone exclusion and bitmapOnly hydration stripping.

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

// MARK: - Recall Director Safety Tests — tombstone exclusion + bitmapOnly hydration

@Suite("RecallDirector safety: tombstone exclusion and bitmapOnly hydration stripping", .scratchDirectory)
struct RecallDirectorSafetyTests {

    // MARK: - 16. unionBestExcludesTombstonedDrawers

    /// Expunge a drawer after indexing it in the corpus, then run corpusOnly
    /// recall with a matching query. The tombstoned drawer must not surface as
    /// a non-nil hit.drawer with a non-nil tombstonedAt.
    ///
    /// Uses corpusOnly so the BM25 lane is guaranteed to run and the
    /// hydrateHits path (which calls allDrawers()) is exercised directly.
    /// CorpusKit and LocusKit are separate stores; expunge tombstones the
    /// LocusKit row but leaves the BM25 index intact — so BM25 still returns
    /// the expunged drawer's ID, making this test non-vacuous.
    ///
    /// Frame-faithful drop: the frame-aware drawerIndex excludes
    /// the tombstoned row, so the BM25-only candidate fails the frame filter and
    /// is DROPPED from result.hits entirely — not emitted as a nil-drawer phantom.
    /// This matches the Rust `.filter(drawer_index.contains_key)` drop. The prior
    /// contract (hit present, drawer nil) is replaced by "hit absent".
    @Test
    func unionBestExcludesTombstonedDrawers() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "owner-tombstone-safety")
        let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
        let storage = InMemoryStorage(configuration: config)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
        let handle = try await kit.open(storage: storage, owner: owner, now: fixedReferenceTime)

        let content = "apple mango tombstone safety recall exclusion test"
        let captureFrame = CaptureFrame(
            content: content,
            channel: .typed,
            room: "tombstone-safety",
            latticeAnchor: .udc("000"),
            addedBy: "safety-tests",
            embeddingModelID: "test-model-v1"
        )
        let drawer = try await kit.capture(handle, captureFrame, now: directorCaptureNow)

        // Register a corpus so BM25 indexes the content under drawer.id.
        // After expunge, the CorpusKit index is unchanged and will still return
        // drawer.id for matching queries — that is the scenario we are testing.
        let corpus = try await attachedCorpus(kit, handle)
        let now = Date(timeIntervalSinceReferenceDate: 2_000_000)
        try await corpus.indexContent(id: drawer.id, now: now)
        try await kit.registerCorpus(corpus, for: handle)

        // Verify expunge precondition: BM25 finds the content BEFORE expunge.
        let preExpungeHits = try await corpus.bm25TopKBySource(query: "apple mango tombstone", limit: 10)
        #expect(
            !preExpungeHits.isEmpty,
            "BM25 must find the indexed content before expunge — if this fails the test setup is broken"
        )

        // Expunge the drawer — sets tombstonedAt in LocusKit; CorpusKit is unchanged.
        _ = try await kit.expunge(handle, ExpungeFrame(
            rowID: drawer.id,
            reason: "test: verify tombstone exclusion from recall results",
            confirmation: true
        ), now: now)

        // Verify expunge worked: allDrawers() (which includes tombstoned rows)
        // must return the tombstoned drawer with state == .tombstoned.
        // The state is stored in adjectiveBitmap (bits 0-5), the field the
        // lifecycle state is defined by; the check reads it rather than the
        // tombstonedAt time.
        let allStored = (try? await kit.estate(for: handle).allDrawers()) ?? []
        let tombstonedInStore = allStored.filter { $0.id == drawer.id && $0.state == .tombstoned }
        #expect(
            !tombstonedInStore.isEmpty,
            "expunge must set state to .tombstoned via adjectiveBitmap — if this fails the expunge path is broken"
        )

        // Run corpusOnly recall with a query that matches the expunged content.
        // BM25 still returns drawer.id; hydrateHits loads allDrawers() and must
        // build the hit with a nil drawer, never the tombstoned one.
        let request = GLKRecallRequest(
            frame: RecallFrame(
                filterChain: [.unconfirmed],
                hydrationLevel: .structured,
                ordering: .byEventTimeDesc
            ),
            mode: .corpusOnly,
            scoring: .raw,
            limit: 10,
            fallback: .failClosed,
            queryText: "apple mango tombstone",
            origin: .internal
        )
        let result = try await kit.recall(handle, request, now: directorCaptureNow.addingTimeInterval(3_600))

        // FRAME-FAITHFUL DROP: the tombstoned drawer's id loaded but failed the
        // default frame filter (tombstone exclusion), so it is dropped entirely.
        // It must not appear in result.hits at all — neither as a tombstoned
        // drawer nor as a nil-drawer phantom.
        #expect(
            !result.hits.contains { $0.id == drawer.id },
            "tombstoned drawer (id=\(drawer.id)) must be DROPPED from result.hits, not surfaced"
        )
        // And no surviving hit may carry a tombstoned drawer.
        for hit in result.hits {
            #expect(
                hit.drawer?.state != .tombstoned,
                "no hit may carry a tombstoned drawer; id=\(hit.id)"
            )
        }
    }

    // MARK: - 17. bitmapOnlyHydrationStripsContentInDirectorPath

    /// RecallDirector's allDrawers bulk-load path must strip content when
    /// hydrationLevel is .bitmapOnly, matching the behaviour RecallStream
    /// already enforces on the locus page-emission path.
    ///
    /// Without the fix, the drawerIndex is built from the unstripped allDrawers()
    /// result; hit.drawer placed from drawerIndex carries full content even when
    /// the request specified .bitmapOnly — bypassing the stripping RecallStream
    /// already applied to the locusSlice.
    @Test
    func bitmapOnlyHydrationStripsContentInDirectorPath() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "owner-bitmaponly-safety")
        let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
        let storage = InMemoryStorage(configuration: config)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
        let handle = try await kit.open(storage: storage, owner: owner, now: fixedReferenceTime)

        let content = "bitmapOnly hydration bypass safety test content corpus"
        let captureFrame = CaptureFrame(
            content: content,
            channel: .typed,
            room: "bitmaponly-safety",
            latticeAnchor: .udc("000"),
            addedBy: "safety-tests",
            embeddingModelID: "test-model-v1"
        )
        _ = try await kit.capture(handle, captureFrame, now: directorCaptureNow)

        let request = GLKRecallRequest(
            frame: RecallFrame(
                filterChain: [.unconfirmed],
                hydrationLevel: .bitmapOnly,
                ordering: .byEventTimeDesc
            ),
            mode: .unionBest,
            scoring: .raw,
            limit: 10,
            fallback: .allowDegraded,
            origin: .internal
        )
        let result = try await kit.recall(handle, request, now: directorCaptureNow.addingTimeInterval(3_600))

        // At least one hit must carry a hydrated drawer to make the content
        // assertion meaningful (the seeded drawer should appear via the locus lane).
        let hydratedHits = result.hits.filter { $0.drawer != nil }
        #expect(
            !hydratedHits.isEmpty,
            "at least one hit must have a non-nil drawer for the bitmapOnly assertion to fire"
        )

        // Every non-nil drawer must have its content stripped to the empty string.
        for hit in result.hits {
            if let drawer = hit.drawer {
                #expect(
                    drawer.content == "",
                    "bitmapOnly hydration must strip content from hit.drawer; got prefix=\(drawer.content.prefix(80).debugDescription)"
                )
            }
        }
    }

    // MARK: - 18. structuredHydrationPreservesContentInDirectorPath

    /// RecallDirector's allDrawers path must preserve full content when
    /// hydrationLevel is .structured. The tombstone + hydration fix must
    /// not regress the .structured (pass-through) case.
    @Test
    func structuredHydrationPreservesContentInDirectorPath() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "owner-structured-safety")
        let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
        let storage = InMemoryStorage(configuration: config)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
        let handle = try await kit.open(storage: storage, owner: owner, now: fixedReferenceTime)

        let content = "structured hydration preservation regression test content"
        let captureFrame = CaptureFrame(
            content: content,
            channel: .typed,
            room: "structured-safety",
            latticeAnchor: .udc("000"),
            addedBy: "safety-tests",
            embeddingModelID: "test-model-v1"
        )
        let drawer = try await kit.capture(handle, captureFrame, now: directorCaptureNow)

        let request = GLKRecallRequest(
            frame: RecallFrame(
                filterChain: [.unconfirmed],
                hydrationLevel: .structured,
                ordering: .byEventTimeDesc
            ),
            mode: .unionBest,
            scoring: .raw,
            limit: 10,
            fallback: .allowDegraded,
            origin: .internal
        )
        let result = try await kit.recall(handle, request, now: directorCaptureNow.addingTimeInterval(3_600))

        // The seeded drawer must appear in results with its content intact.
        let seededHit = result.hits.first { $0.id == drawer.id }
        #expect(seededHit != nil, "seeded drawer must appear in unionBest results")
        #expect(
            seededHit?.drawer?.content == content,
            "structured hydration must preserve drawer content; expected=\(content.debugDescription) got=\(seededHit?.drawer?.content.debugDescription ?? "nil")"
        )
    }

    // MARK: - 18b. denseFirstPoolBodyFreeStructuredTopKHydrated

    /// Body-free pool load + late hydration (steps 3+4): a `.structured`
    /// unionBest recall over a multi-drawer estate must return the SAME hit ids
    /// (set) as the `.full` recall — the pool is loaded body-free, but the
    /// returned set is late-hydrated so content is present on the top-k hits.
    /// This proves the deferral changed WHEN bodies load, not WHAT is returned.
    /// Note: the dense float lane is dark in this test (no corpus is registered);
    /// the "dense-first" label in the function name refers to pool hydration
    /// ordering, not to the dense signal lane contributing hits.
    @Test
    func denseFirstPoolBodyFreeStructuredTopKHydrated() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "owner-densefirst-equiv")
        let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
        let storage = InMemoryStorage(configuration: config)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
        let handle = try await kit.open(storage: storage, owner: owner, now: fixedReferenceTime)

        // Seed a pool wider than the recall limit so a true pool/return split
        // exists (the pool is body-free; only the returned top-k is hydrated).
        var seededContent: [String: String] = [:]
        for i in 0..<20 {
            let body = "dense-first equivalence drawer number \(i) unique body text"
            let f = CaptureFrame(
                content: body, channel: .typed, room: "df-equiv",
                latticeAnchor: .udc("000.00\(i % 10)"), addedBy: "df-tests",
                embeddingModelID: "test-model-v1")
            let d = try await kit.capture(handle, f, now: directorCaptureNow.addingTimeInterval(TimeInterval(i)))
            seededContent[d.id] = body
        }

        func recall(_ level: LocusKit.HydrationLevel) async throws -> [RecallHit] {
            let request = GLKRecallRequest(
                frame: RecallFrame(
                    filterChain: [.unconfirmed], hydrationLevel: level,
                    limit: 5, ordering: .byEventTimeDesc),
                mode: .unionBest, scoring: .raw, limit: 5,
                fallback: .allowDegraded,
                origin: .internal)
            return try await kit.recall(handle, request, now: directorCaptureNow.addingTimeInterval(3_600)).hits
        }

        let structuredHits = try await recall(.structured)
        let fullHits = try await recall(.full)

        // EQUIVALENCE: the returned id sets match across hydration levels — the
        // body-free pool load did not change selection.
        #expect(Set(structuredHits.map(\.id)) == Set(fullHits.map(\.id)),
                "structured and full must return the same hit ids; the body-free pool must not change selection")
        #expect(structuredHits.count <= 5)

        // LATE HYDRATION (transitional safety): every returned top-k hit carries
        // its real content at .structured — the body was read late, for the
        // returned ids only, and matches what was seeded.
        for hit in structuredHits {
            #expect(hit.drawer?.content == seededContent[hit.id],
                    "structured returned hit must carry its late-hydrated body; id=\(hit.id)")
        }
    }
}
