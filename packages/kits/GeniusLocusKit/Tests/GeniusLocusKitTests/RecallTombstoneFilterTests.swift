// RecallTombstoneFilterTests.swift
//
// CorpusKit's tombstone rule on every GLK read of the shared VectorStore
// (CORPUSKIT_SPEC I-25, ruling R-71; GENIUSLOCUSKIT_SPEC "Tombstoned content
// leaves every vector read"). A removal whose vector rows a shared
// representation family keeps leaves the rows in the store and the content
// tombstoned in `corpus_index_state` (removed + bit 16). GLK queries that
// store directly, so each entry point below must drop the tombstoned content
// id itself, through CorpusKit's batched `removedContentIDs(among:)`.
//
// Each test tombstones a drawer the way CorpusKit's remove path does when a
// shared family keeps the rows (`softRemove(contentID:now:sharedRowsRetained:)`),
// so the drawer's LocusKit row and its vector rows stay, and then shows the
// entry point no longer returns it. The Rust twin is
// rust/tests/recall_tombstone_filter.rs.

import Testing
import Foundation
import CorpusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitTestSupport
import SubstrateTypes
import GeniusLocusKitTestSupport
@testable import SubstrateML
@testable import SynapseKit
@testable import GeniusLocusKit

private typealias Engram = Fingerprint256

@Suite("Recall drops CorpusKit-tombstoned content on every shared-VectorStore read")
struct RecallTombstoneFilterTests {

    let now = Date(timeIntervalSince1970: 1_750_000_000)

    /// A provisioned `.glk` estate (LocusKit + Corpus + the shared VectorStore)
    /// and the storage CorpusKit's index state lives on.
    func provisionGLKEstate() async throws -> (GeniusLocusKit, EstateHandle, any Storage) {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let params = EstateProvisionParams(
            estateName: "Recall Tombstone Filter Estate",
            kind: .glk,
            zoomWindowLow: 1,
            zoomWindowHigh: 10,
            frameworkProfile: "KnowledgeWork",
            syncMode: .none,
            lifetime: .ephemeral)
        let handle = try await kit.provision(
            newDatabase: try await newEstateDatabase(storage),
            storage: storage, owner: OwnerCredentials(ownerIdentifier: "owner-tombstone-filter"),
            params: params, embeddingModels: [.deterministic], now: now)
        return (kit, handle, storage)
    }

    func frame(_ content: String, room: String = "tombstone-filter") -> CaptureFrame {
        CaptureFrame(
            content: content, channel: .typed, room: room,
            latticeAnchor: .udc("000"), addedBy: "tombstone-filter-tests",
            embeddingModelID: "test-model-v1")
    }

    /// Tombstone `id` as CorpusKit's remove path does when a claimed family keeps
    /// the vector rows: the index-state row becomes removed with bit 16, and no
    /// vector row is deleted. A drawer CorpusKit never indexed gets its row first,
    /// because `softRemove` leaves an absent row absent.
    func tombstone(_ id: String, storage: any Storage) async throws {
        let indexState = CorpusIndexStateStore(storage: storage)
        if try await indexState.state(for: id) == nil {
            try await indexState.advance(CorpusIndexState(
                contentID: id, revision: 1, digest: "planted", indexVersion: 1,
                appliedCursor: nil, updatedAt: now))
        }
        try await indexState.softRemove(contentID: id, now: now, sharedRowsRetained: true)
        let state = try #require(try await indexState.state(for: id))
        #expect(state.isRemoved && state.isSharedRowsRetained)
    }

    func request(
        _ mode: GLKRecallMode, query: String? = nil, limit: Int = 50,
        fallback: RecallFallbackPolicy = .failClosed
    ) -> GLKRecallRequest {
        GLKRecallRequest(
            frame: RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .structured,
                               ordering: .byEventTimeDesc),
            mode: mode, scoring: .raw, limit: limit, fallback: fallback,
            queryText: query, origin: .internal)
    }

    // MARK: - RecallDirector lanes

    /// The corpusOnly, hybrid, unionBest, locusOnly and nodeTreeNative lanes: the
    /// drawer is recalled while live, and not once it is tombstoned, although its
    /// LocusKit row and its vector rows are still there.
    @Test(arguments: [GLKRecallMode.corpusOnly, .hybrid, .unionBest, .locusOnly, .nodeTreeNative])
    func recallLanesDropTombstonedDrawer(mode: GLKRecallMode) async throws {
        let (kit, handle, storage) = try await provisionGLKEstate()
        defer { Task { try? await kit.close(handle) } }
        let content = "xenon krypton argon noble gas periodic table element"
        let removed = try await kit.capture(handle, frame(content), mode: .impatient, now: now)
        let kept = try await kit.capture(
            handle, frame("osmium iridium platinum dense transition metal"), mode: .impatient, now: now)

        let before = try await kit.recall(handle, request(mode, query: content), now: now.addingTimeInterval(3_600))
        #expect(before.hits.contains { $0.id == removed.id }, "the live drawer is recalled")

        try await tombstone(removed.id, storage: storage)
        // The tombstone is written straight to CorpusKit's table, past GLK's
        // verbs, so nothing moved the recall generation; a verb's removal moves
        // it. Move it here so unionBest reads afresh instead of serving the
        // fetch cached by the recall above.
        await kit.bumpRecallGeneration(handle)
        let after = try await kit.recall(handle, request(mode, query: content), now: now.addingTimeInterval(3_600))
        #expect(!after.hits.contains { $0.id == removed.id },
                "\(mode): a tombstoned drawer never comes back through the vector lane; sources \(after.hits.first { $0.id == removed.id }?.sources ?? [])")
        let keptAfter = try await kit.recall(handle, request(mode, query: kept.content), now: now.addingTimeInterval(3_600))
        #expect(keptAfter.hits.contains { $0.id == kept.id }, "live content is still recalled")
    }

    /// The bitmap drain of the locusOnly and nodeTreeNative lanes fills the limit with
    /// live drawers. Three drawers, limit 2, the newest tombstoned: the result is the two
    /// older live drawers. Were the filter applied after the limit cut, the tombstoned
    /// newest would take one of the two slots and the result would hold one live drawer.
    @Test(arguments: [GLKRecallMode.locusOnly, .nodeTreeNative])
    func locusOnlyLaneFillsLimitWithLiveDrawers(mode: GLKRecallMode) async throws {
        let (kit, handle, storage) = try await provisionGLKEstate()
        defer { Task { try? await kit.close(handle) } }
        var ids: [String] = []
        for index in 0..<3 {
            let drawer = try await kit.capture(
                handle, timedFrame("locus limit drawer \(index)", eventTime: now.addingTimeInterval(Double(index))), now: now.addingTimeInterval(TimeInterval(index)))
            ids.append(drawer.id)
        }
        let newest = try #require(ids.last)
        try await tombstone(newest, storage: storage)
        await kit.bumpRecallGeneration(handle)

        let result = try await kit.recall(handle, request(mode, limit: 2), now: now.addingTimeInterval(3_600))
        #expect(!result.hits.contains { $0.id == newest },
                "\(mode): the tombstoned newest drawer is not served (got \(result.hits.map(\.id)))")
        #expect(Set(result.hits.map(\.id)) == Set(ids.dropLast()),
                "\(mode): limit 2 fills with the two live drawers (got \(result.hits.count) hits)")
    }

    // MARK: - Distillation lane

    /// `findNearestDistilled` drops the tombstoned drawer and, at `limit: 1`,
    /// widens past it: the next live drawer fills the slot.
    @Test func findNearestDistilledDropsAndWidens() async throws {
        let (kit, handle, storage) = try await provisionGLKEstate()
        defer { Task { try? await kit.close(handle) } }
        let store = try #require(await kit.registeredVectorStore(for: handle))
        var ids: [String] = []
        for body in ["first planted row", "second planted row"] {
            let drawer = try await kit.capture(handle, frame(body), now: now.addingTimeInterval(TimeInterval(ids.count)))
            try await store.addVector(
                itemID: drawer.id, engram: .zero, modelID: "distillation-features-v1",
                modelVersion: "v1", filedAt: now)
            ids.append(drawer.id)
        }
        let nearest = try await kit.findNearestDistilled(handle, engram: .zero, limit: 1)
        let first = try #require(nearest.first?.itemID)

        try await tombstone(first, storage: storage)
        let after = try await kit.findNearestDistilled(handle, engram: .zero, limit: 1)
        #expect(after.map(\.itemID) == ids.filter { $0 != first },
                "the tombstoned row leaves and the next live row takes its place")
    }

    /// The corpusOnly and hybrid fingerprint lanes drop a tombstoned drawer. The Hamming
    /// lane is filtered as well, so the tombstoned drawer can come back only through the
    /// `distillation-features-v1` lane: its planted row equals the query fingerprint, and
    /// its text shares no word with the query, so BM25 cannot surface it. The live drawer
    /// is still recalled.
    @Test(arguments: [GLKRecallMode.corpusOnly, .hybrid])
    func fingerprintLaneDropsTombstonedDrawer(mode: GLKRecallMode) async throws {
        let (kit, handle, storage) = try await provisionGLKEstate()
        defer { Task { try? await kit.close(handle) } }
        let store = try #require(await kit.vectorStores[handle])
        let query = "Geneva Conference kept drawer"
        // `.impatient` indexes each drawer before the recall below; the default capture
        // leaves it unindexed, so the recall would miss the live drawer for that reason alone.
        let victim = try await kit.capture(
            handle, frame("Kitchen inventory note for the pantry shelf"), mode: .impatient, now: now)
        let kept = try await kit.capture(handle, frame(query), mode: .impatient, now: now)
        // RecallDirector ranks the fingerprint lane against the query fingerprint, so a
        // row equal to it is the nearest row in that lane.
        let fingerprint = DistillationPipeline.queryFingerprint(
            query: query, extractFeatures: DistillationPipeline.defaultExtractor)
        try await store.addVector(
            itemID: victim.id, engram: fingerprint, modelID: "distillation-features-v1",
            modelVersion: "1", filedAt: now)
        try await tombstone(victim.id, storage: storage)

        let result = try await kit.recall(handle, request(mode, query: query), now: now.addingTimeInterval(3_600))
        #expect(!result.hits.contains { $0.id == victim.id },
                "\(mode): a tombstoned drawer does not come back through the fingerprint lane")
        #expect(result.hits.contains { $0.id == kept.id }, "\(mode): the live drawer is still recalled")
    }

    // MARK: - Fixture bodies for the brain-pass and container gates

    let clusterBodies = [
        "Project Falcon deadline moved to March. Falcon deploy target is the staging cluster. Maria owns the Falcon rollout checklist.",
        "Project Falcon deadline moved to March. Falcon deploy target is the staging cluster. Maria owns the Falcon rollout checklist now.",
        "Project Falcon deadline moved to March again. Falcon deploy target is the staging cluster. Maria owns the Falcon rollout checklist.",
        "Project Falcon deadline moved to March. Falcon deploy target remains the staging cluster. Maria owns the Falcon rollout checklist.",
    ]
    let distinctBodies = [
        "Grandmother's lasagna recipe uses fresh basil. The oven runs hot at 400 degrees. Sunday dinners start at six.",
        "The telescope needs a new focuser knob. Jupiter rises after midnight this week. Collimation drifts in cold air.",
    ]

    let containerBodies = [
        "the lease watcher renews the worker lease every ten seconds",
        "the lease watcher reports a lost worker to the scheduler",
        "the recovery runbook restarts a stalled lease watcher",
        "the lease watcher writes its heartbeat to the shared queue",
    ]

    // MARK: - Helpers shared by the lane, browse and failure-rule gates

    /// A capture frame with a fixed event time, so the browse head order is set by
    /// the test and not by the wall clock.
    func timedFrame(_ content: String, eventTime: Date) -> CaptureFrame {
        CaptureFrame(
            content: content, channel: .typed, room: "tombstone-filter",
            latticeAnchor: .udc("000"), addedBy: "tombstone-filter-tests",
            embeddingModelID: "test-model-v1", eventTime: eventTime)
    }

    /// A unionBest request over the default frame. Without `query` the request is a
    /// browse. `frontierK` and `fallback` pass through as given.
    func recallRequest(
        query: String? = nil, frontierK: Int? = nil, limit: Int = 50,
        fallback: RecallFallbackPolicy = .failClosed
    ) -> GLKRecallRequest {
        GLKRecallRequest(
            frame: RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .structured,
                               ordering: .byEventTimeDesc),
            mode: .unionBest, scoring: .raw, limit: limit, fallback: fallback,
            queryText: query, origin: .internal, frontierK: frontierK)
    }
}
