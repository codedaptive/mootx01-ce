// ConnectedRecallTests.swift
//
// Connected recall's own steps (SPEC § 4.13): the reciprocal-rank fusion of
// the anchor ranking with the walk ranking, and the source lane each row
// carries. The Rust twin is `connected_recall_fuses_anchor_and_walk_rows_with_source_tags`
// in `rust/src/connected_recall/tests.rs`.
//
// The fusion test uses scripted GeniusLocusKit reads, with twenty anchor hits,
// A first. Its Rust twin builds that shape on a live in-memory estate.
// The empty-wing characterization test uses a live in-memory estate in Swift too.
// Over 150 lines: one suite's tests; the small-files rule starts a new test file past 300 lines.

import Testing
import Foundation
import GeniusLocusKit
import CorpusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import LocusKit
@testable import SynapseKit
@testable import CognitionKit
import CognitionKitTestSupport

@Suite("ConnectedRecallTests")
struct ConnectedRecallTests {

    /// Wing of every drawer and tunnel here; the recipe reads tunnels for it.
    private static let wing = "w"

    /// Swift drawer ids are upper-case: the walk ranks `UUID.uuidString`, and a
    /// row is `both` only when its walk id equals its anchor id.
    private static func id(_ n: Int) -> String { String(format: "00000000-0000-4000-8000-%012d", n) }

    /// A, the first anchor and the only seed with an edge.
    private static let anchorA = makeTestDrawer(id: id(100), content: "anchor A", parentNodeId: "node-ledger")
    /// The other nineteen anchors, in anchor rank order 2...20.
    private static let fillers = (1...19).map {
        makeTestDrawer(id: id($0), content: "filler \($0)", parentNodeId: "node-daybook")
    }
    /// W, reached only by the tunnel from A. Its id is the largest a UUID can
    /// be, so every id tie-break that involves W puts W second.
    private static let walkOnlyW = makeTestDrawer(
        id: "FFFFFFFF-FFFF-4FFF-BFFF-FFFFFFFFFFFF", content: "walk-only W", parentNodeId: "node-archive")

    private static let liveTime = Date(timeIntervalSinceReferenceDate: 1_000_000)
    private static let liveQuery = "quarterly reconciliation ledger"
    private static let liveAnchorContent = "The quarterly reconciliation ledger closed at 4217 pounds."

    private struct LiveFixture {
        let kit: GeniusLocusKit
        let handle: EstateHandle
        let estate: LocusKit.Estate
        let corpus: CorpusContentEngine
        let vectors: VectorStore
    }

    private func openFixture() async throws -> LiveFixture {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "connected-empty-wing")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let estate = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Self.liveTime)
        let handle = try await kit.open(storage: storage, owner: owner, now: Self.liveTime)
        let corpus = try await CorpusContentEngine(
            storage: storage,
            configuration: CorpusContentConfiguration(mode: .attached, indexUnit: .wholeContent),
            source: LocusDrawerCorpusContentSource(estate: estate), models: [.default])
        let vectorStorage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await vectorStorage.migrate(to: VectorStore.schemaDeclaration)
        return LiveFixture(kit: kit, handle: handle, estate: estate, corpus: corpus,
                           vectors: VectorStore(storage: vectorStorage))
    }

    private func captureDrawer(_ f: LiveFixture, room: String, content: String) async throws -> Drawer {
        try await f.kit.capture(f.handle, CaptureFrame(
            content: content, channel: .typed, room: room, latticeAnchor: .udc("000"),
            addedBy: "tester", embeddingModelID: "test-model-v1", wing: Self.wing), now: Self.liveTime)
    }

    private func indexAnchor(_ f: LiveFixture, _ drawer: Drawer) async throws {
        try await f.corpus.indexContent(id: drawer.id, now: Self.liveTime)
        let engram = try await f.corpus.embed(drawer.content)
        let modelID = await f.corpus.modelID
        try await f.vectors.addVector(itemID: drawer.id, engram: engram, modelID: modelID,
                                      modelVersion: "1.0", filedAt: Self.liveTime)
        try await f.kit.registerCorpus(f.corpus, for: f.handle)
        await f.kit.registerVectorStore(f.vectors, for: f.handle)
    }

    // slow: live estate and FDC build
    @Test func connectedRecallEmptyWingNormalCapture() async throws {
        try await withSharedCognitionLock {
            let f = try await openFixture()
            let anchor = try await captureDrawer(f, room: "ledger", content: Self.liveAnchorContent)
            let tunnelTarget = try await captureDrawer(f, room: "hall", content: "Tunnel target note.")
            let associationTarget = try await captureDrawer(f, room: "archive", content: "Association target note.")
            try await indexAnchor(f, anchor)
            _ = try await f.kit.captureTunnel(f.handle, TunnelCaptureFrame(
                sourceWing: Self.wing, sourceRoom: "ledger", targetWing: Self.wing, targetRoom: "hall",
                label: "relates", addedBy: "tester", sourceDrawerId: anchor.id,
                targetDrawerId: tunnelTarget.id, kind: .references), now: Self.liveTime)
            _ = try await f.kit.associate(f.handle, .init(a: anchor.id, b: associationTarget.id, weight: 1), now: Self.liveTime)

            let matches = try await ConnectedRecall.run(
                kit: f.kit, handle: f.handle, query: Self.liveQuery, wing: "",
                filter: .unconfirmed, limit: 10, now: Self.liveTime)
            // The tunnel target reaches the result as an ANCHOR row: GLK's scored
            // recall proposes a hit's tunnel neighbours, whatever wing the recipe
            // passes. The empty-wing tunnel read finds no rows (capture refuses an
            // empty source wing), so the walk runs over the association alone and
            // reaches only the association target.
            // Fused scores: anchor 1/61 + 1/61; tunnel target (anchor rank 2) and
            // association target (walk rank 2) tie at 1/62, and fusion orders a tie
            // by id string; the ids are capture-generated, so the expected tail is
            // sorted by id the same way.
            let tied = [[tunnelTarget.id, "anchor", "hall", "Tunnel target note."],
                        [associationTarget.id, "walk", "archive", "Association target note."]]
                .sorted { $0[0] < $1[0] }
            #expect(matches.map { [$0.id, $0.source, $0.room, $0.content] }
                == [[anchor.id, "both", "ledger", Self.liveAnchorContent]] + tied)
        }
    }

    // Expected order, by hand (k = 60, ranks from 1):
    //   anchor lane: A = 1/61, F1 = 1/62, F2 = 1/63, ... F19 = 1/80.
    //   walk lane: the graph is the single edge A-W and only A has an edge, so
    //   only A's walk runs. W is reachable only from A, so each step on W follows
    //   a step on A and W's visit count never exceeds A's; a tie goes to the
    //   smaller id, which is A. The walk ranking is [A, W] whatever the RNG draws.
    //   fused: A = 1/61 + 1/61, F1 = 1/62, W = 1/62, F2 = 1/63.
    //   F1 and W tie exactly at 1/62; the id tie-break puts F1 first.
    //   limit 4 keeps [A, F1, W, F2]: A is in both lanes, F1 and F2 only in the
    //   anchor lane, W only in the walk lane.
    @Test("connected recall fuses anchor and walk rows by RRF and tags each row's source")
    func connectedRecallFusesAnchorAndWalkRowsWithSourceTags() async throws {
        let anchors = [Self.anchorA] + Self.fillers
        let reads = RecipeEstateReadsFake()
        await reads.scriptRecallRequest { _, request in
            makeRecallResult(request: request, hits: anchors.enumerated().map { rank, drawer in
                makeRecallHit(drawer, score: 1 / Float(61 + rank))
            })
        }
        let tunnels = makeTestTunnels([(Self.anchorA.id, Self.walkOnlyW.id)], wing: Self.wing)
        await reads.scriptRecallTunnels { _, wing, restricted in
            wing == Self.wing && !restricted ? tunnels : []
        }
        await reads.scriptRecallAssociations { _ in [] }
        await reads.scriptHydrateMatchingFrame { _, ids, _, _ in
            ids.contains(Self.walkOnlyW.id) ? [Self.walkOnlyW] : []
        }
        await scriptRoomNames(
            reads,
            rooms: ["node-ledger": "ledger", "node-daybook": "daybook", "node-archive": "archive"],
            wing: Self.wing)

        let matches = try await ConnectedRecall.run(
            reads: reads, handle: makeTestHandle(), query: "ledger", wing: Self.wing,
            filter: .unconfirmed, limit: 4, now: Self.liveTime)

        #expect(matches.map(\.id) == [Self.anchorA.id, Self.fillers[0].id, Self.walkOnlyW.id, Self.fillers[1].id])
        #expect(matches.map(\.source) == ["both", "anchor", "walk", "anchor"])
    }
}
