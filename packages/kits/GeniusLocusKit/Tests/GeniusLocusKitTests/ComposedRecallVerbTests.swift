// ComposedRecallVerbTests.swift
//
// The handle-scoped composed-recall verbs (the Verbs/GeniusLocusKit+chainWalk.swift set)
// against the shared fixture Tests/Conformance/composed_recall_vectors.json,
// case for case with the Rust twin rust/tests/composed_recall_verbs.rs.
//
// The estate: every fixture drawer is captured once into its wing and room
// (so the node tree resolves its placement) and re-filed under its fixed id,
// event time and lineage; the temporary capture is expunged, and a drawer the
// fixture marks superseded is moved there by the supersede transition.
// Tunnels are written straight to the store (the tombstoned one first, so the
// one-parent-per-child check, which ignores tombstoned rows, admits the
// child's live parent edge). The fixture model is the estate's active encoder
// model; span rows are written to a standalone vector store under it; a fixed
// query encoder returns the fixture's query vector, so no model runs. BM25
// reads the estate's attached CorpusKit engine, indexed over every fixture
// drawer under its fixed id.

import Foundation
import CorpusKit
import CorpusKitProviders
@testable import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import SynapseKit
import Testing
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

/// A query encoder that returns one fixed vector: the span score reads rows,
/// never a model.
private struct FixedQueryEncoder: SpanRerankEncoding {
    let modelID: String
    let vector: [Float]
    func encodeQuery(_ text: String) async throws -> [Float] { vector }
}

@Suite("ComposedRecall verbs (shared fixture)", .serialized)
struct ComposedRecallVerbTests {

    struct Seeded {
        let kit: GeniusLocusKit
        let handle: EstateHandle
        let fixture: ComposedRecallFixture
    }

    private func sensitivity(_ raw: String) -> AdjectiveSensitivity {
        switch raw {
        case "normal": return .normal
        case "restricted": return .restricted
        default: fatalError("unknown sensitivity \(raw)")
        }
    }

    /// Build the fixture estate. `corpus` and `span` register the BM25 and
    /// span sources; without them the columns are absent.
    private func seed(corpus withCorpus: Bool = true, span withSpan: Bool = true) async throws -> Seeded {
        let fixture = try ComposedRecallFixture.load()
        let now = fixture.time(0)
        let owner = OwnerCredentials(ownerIdentifier: "composed-recall-fixture")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
        let store = try await DrawerStore(storage: storage, now: now)
        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: storage, owner: owner, now: now)
        let estate = try await kit.estate(for: handle)

        let registry = EncoderModelStore(storage: storage)
        try await registry.upsert(EncoderModelRow(
            modelID: fixture.model_id, modelVersion: fixture.model_version, dim: fixture.dim,
            queryPrefix: "", docPrefix: "", pooling: .mean, tokenizerHash: "fixture",
            windowWords: 60, overlapDivisor: 2, maxSpans: 8, maxSequence: 256))
        try await registry.activate(modelID: fixture.model_id)
        let vectorStorage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await vectorStorage.migrate(to: VectorStore.schemaDeclaration)
        let vectors = VectorStore(storage: vectorStorage)
        await kit.registerVectorStore(vectors, for: handle)

        for spec in fixture.drawers {
            let captured = try await kit.capture(handle, CaptureFrame(
                content: spec.content, channel: .typed, room: spec.room, latticeAnchor: .udc("000"),
                addedBy: "composed-fixture", embeddingModelID: "composed-fixture",
                sensitivity: sensitivity(spec.sensitivity), wing: spec.wing), now: fixture.time(spec.offset))
            let lineage = fixture.id(spec.lineage_of ?? spec.key)
            let stable = Drawer(
                id: spec.id, content: captured.content, parentNodeId: captured.parentNodeId,
                sourceFile: captured.sourceFile, chunkIndex: captured.chunkIndex, addedBy: captured.addedBy,
                filedAt: fixture.time(spec.offset), eventTime: fixture.time(spec.offset),
                embeddingModelID: captured.embeddingModelID, tombstonedAt: nil, removedByBatch: nil,
                provenance: captured.provenance,
                adjectiveBitmap: captured.adjectiveBitmap,
                operationalBitmap: captured.operationalBitmap, lineageID: UUID(uuidString: lineage)!,
                udcCode: captured.udcCode, udcFacets: captured.udcFacets, wikidataQID: captured.wikidataQID,
                wikidataQidsSecondary: captured.wikidataQidsSecondary, sscFacts: captured.sscFacts,
                subject: captured.subject, subjectPipelineVersion: captured.subjectPipelineVersion,
                subjectAt: captured.subjectAt)
            try await store.addDrawer(stable, now: now)
            _ = try await store.expungeGated(drawerId: captured.id, changedBy: "composed-fixture",
                                             reason: "Remove the capture that placed the fixture room", now: now)
            if spec.state == "superseded" {
                // Filed active, then moved through the gate's own supersede
                // transition: a write may not encode a non-capture state.
                try await store.mutateState(drawerId: spec.id, to: .superseded, via: .supersede,
                                            changedBy: "composed-fixture", now: now)
            }
            if spec.span_indexed { _ = try await estate.setSpanIndexed(drawerId: spec.id, now: now) }
            if !spec.rows.isEmpty {
                try await vectors.writeSpanVectors(
                    itemID: spec.id, modelID: fixture.model_id, modelVersion: fixture.model_version,
                    spans: spec.rows.map { SpanVectorInput(index: $0.index, int8: $0.int8, scale: $0.scale,
                                                           startWord: 0, endWord: 1, contentVersion: "fixture") },
                    filedAt: now)
            }
        }

        for spec in fixture.tunnels.filter(\.tombstoned) + fixture.tunnels.filter({ !$0.tombstoned }) {
            let source = fixture.drawer(spec.source), target = fixture.drawer(spec.target)
            try await store.addTunnel(Tunnel(
                id: spec.id, sourceWing: source.wing, sourceRoom: source.room, sourceDrawerId: source.id,
                targetWing: target.wing, targetRoom: target.room, targetDrawerId: target.id,
                label: spec.kind, kind: ComposedRecallFixture.kind(spec.kind), addedBy: "composed-fixture",
                filedAt: fixture.time(spec.offset),
                tombstonedAt: spec.tombstoned ? fixture.time(spec.offset + 1) : nil))
        }

        for spec in fixture.facts {
            let extraction = KGFactExtractionMetadata(
                evidenceQuote: "", evidenceStart: -1, evidenceEnd: -1,
                evidenceStartUTF8Byte: -1, evidenceEndUTF8Byte: -1, sourceDigest: "",
                extractorProviderID: "", extractorModelID: "", extractorModelVersion: "",
                extractionSchemaVersion: "", searchProjection: spec.search_projection,
                searchProjectionVersion: "fixture", operationalBitmap: 0)
            _ = try await kit.captureKGFact(
                handle, id: spec.id, subject: spec.subject, predicate: spec.predicate,
                object: spec.object, sourceDrawerID: "", extraction: extraction, now: now)
            try await vectors.writeSpanVectors(
                itemID: spec.id, modelID: fixture.model_id, modelVersion: fixture.model_version,
                spans: spec.rows.map { SpanVectorInput(index: $0.index, int8: $0.int8, scale: $0.scale,
                                                       startWord: 0, endWord: 1, contentVersion: "") },
                filedAt: now)
        }

        if withCorpus {
            // The corpus supplies only BM25 here. Indexing reads every fixture
            // drawer, superseded ones included, so it sees all the fixture texts
            // and lengths; no assertion reads a trained dense lane.
            // Span/fact scores use the fixture's separately stored vectors.
            let corpus = try await attachedCorpus(kit, handle, models: [.deterministic])
            for spec in fixture.drawers {
                #expect(try await corpus.indexContent(id: spec.id, now: now), "fixture: \(spec.key) resolves")
            }
            try await kit.registerCorpus(corpus, for: handle)
        }
        if withSpan {
            await kit.registerSpanRerank(
                FixedQueryEncoder(modelID: fixture.model_id, vector: fixture.verbs.span_query_vector),
                spanVectors: SynapseSpanVectorReader(store: vectors), for: handle)
        }
        return Seeded(kit: kit, handle: handle, fixture: fixture)
    }

    @Test("chainWalk: breadth first, one read per step, sorted steps, anchors excluded, ceiling")
    func chainWalk() async throws {
        // Graph traversal reads the unchanged fixture rows and tunnels, not score sources.
        let s = try await seed(corpus: false, span: false)
        for c in s.fixture.verbs.chain_walk {
            let out = try await s.kit.chainWalk(
                s.handle, anchors: c.anchors.map(s.fixture.id),
                kinds: Set(c.kinds.map { TunnelKind(rawValue: $0)! }),
                direction: TunnelReadDirection(rawValue: c.direction)!, depth: c.depth, ceiling: c.ceiling)
            #expect(out.map(s.fixture.key) == c.expected, "\(c.name)")
        }
    }

    @Test("boundRows: the filter's admitted rows, in id order, with wing and room")
    func boundRows() async throws {
        // Filtering and room/wing projection do not read corpus or span scores.
        let s = try await seed(corpus: false, span: false)
        for c in s.fixture.verbs.bound_rows {
            let filter: Filter = c.filter.event_before.map { .eventBefore(s.fixture.time($0)) }
                ?? .eventAfter(s.fixture.time(c.filter.event_after!))
            let out = try await s.kit.boundRows(s.handle, ids: c.ids.map(s.fixture.id), filter: filter)
            let observed = out.map {
                ComposedRecallFixture.BoundRow(
                    key: s.fixture.key($0.id), offset: Int($0.eventTime.timeIntervalSince1970) - s.fixture.base_time,
                    wing: $0.wing, room: $0.room)
            }
            #expect(observed == c.expected, "\(c.name): observed \(observed)")
        }
    }

    @Test("tunnelsAmong: both ends in the set, filedAt then id order")
    func tunnelsAmong() async throws {
        // Tunnel membership/order is independent of either scoring source.
        let s = try await seed(corpus: false, span: false)
        for c in s.fixture.verbs.tunnels_among {
            let out = try await s.kit.tunnelsAmong(
                s.handle, ids: c.ids.map(s.fixture.id), kinds: Set(c.kinds.map { TunnelKind(rawValue: $0)! }))
            #expect(out.map(\.id) == c.expected, "\(c.name)")
        }
    }

    @Test("spanScores: the best span cosine per id from resident rows")
    func spanScores() async throws {
        // Resident span rows and the fixed query encoder suffice; BM25 is unused.
        let s = try await seed(corpus: false)
        let c = s.fixture.verbs.span_scores
        let out = try #require(try await s.kit.spanScores(s.handle, ids: c.ids.map(s.fixture.id), query: s.fixture.verbs.query))
        let observed = Dictionary(uniqueKeysWithValues: out.map { (s.fixture.key($0.key), $0.value) })
        #expect(observed == c.expected)
    }

    @Test("score verbs: bm25, span and fact columns per unit")
    func scoreUnits() async throws {
        let s = try await seed()
        for (index, c) in s.fixture.verbs.score_units.enumerated() {
            let units = c.units.map(s.fixture.unit)
            let query = s.fixture.verbs.query
            let out: [ComposedUnit]?
            switch c.signal {
            case .bm25: out = try await s.kit.scoreUnitsBM25(s.handle, units: units, query: query, aggregate: c.aggregate)
            case .span: out = try await s.kit.scoreUnitsSpan(s.handle, units: units, query: query, aggregate: c.aggregate)
            case .fact:
                out = try await s.kit.scoreUnitsFact(
                    s.handle, units: units, query: query, aggregate: c.aggregate, now: s.fixture.time(0))
            }
            let scored = try #require(out, "case \(index): column present")
            let observed = scored.map { $0.scores[c.signal.rawValue] ?? .nan }
            #expect(observed == c.expected, "case \(index) \(c.signal) \(c.aggregate): observed \(observed)")
            #expect(scored.map { $0.members } == units.map { $0.members }, "case \(index): units unchanged")
        }
    }

    @Test("score verbs: no corpus or no span encoder leaves the column absent")
    func absentSources() async throws {
        let s = try await seed(corpus: false, span: false)
        let units = s.fixture.verbs.score_units[0].units.map(s.fixture.unit)
        #expect(try await s.kit.scoreUnitsBM25(s.handle, units: units, query: "trail running", aggregate: .max) == nil)
        #expect(try await s.kit.scoreUnitsSpan(s.handle, units: units, query: "trail running", aggregate: .max) == nil)
        #expect(try await s.kit.spanScores(s.handle, ids: [s.fixture.id("a-s1-1")], query: "trail running") == nil)
    }

    @Test("applyRevisions: supersedes tunnel and superseded lineage")
    func applyRevisions() async throws {
        // Revision resolution reads lineage and supersedes tunnels, not scores.
        let s = try await seed(corpus: false, span: false)
        for c in s.fixture.verbs.apply_revisions {
            let out = try await s.kit.applyRevisions(s.handle, units: c.units.map(s.fixture.unit))
            #expect(out.map(\.replacedBy) == c.expected)
        }
    }

    @Test("hydrateUnits: bodies in member order within the budget, the cut member, the withheld count")
    func hydrateUnits() async throws {
        // Bodies, budget cuts and sensitivity are canonical-row reads, not scores.
        let s = try await seed(corpus: false, span: false)
        let c = s.fixture.verbs.hydrate
        let units = c.units.map(s.fixture.unit)
        let out = try await s.kit.hydrateUnits(
            s.handle, units: units, frame: RecallFrame(filterChain: [], limit: 1), budgetChars: c.budget_chars)
        #expect(out.withheld == c.withheld)
        #expect(out.units.map(\.unit) == units)
        #expect(out.units.map { $0.bodies.map { s.fixture.key($0.id) } } == c.expected.map(\.bodies))
        #expect(out.units.map { $0.cutMemberID.map(s.fixture.key) } == c.expected.map(\.cut))
        for body in out.units.flatMap(\.bodies) {
            #expect(body.content == s.fixture.drawer(s.fixture.key(body.id)).content)
        }
    }

    @Test("a stale handle is refused")
    func staleHandle() async throws {
        // A closed handle refuses these reads before any scoring source is used.
        let s = try await seed(corpus: false, span: false)
        try await s.kit.close(s.handle)
        await #expect(throws: GeniusLocusKitError.self) {
            _ = try await s.kit.chainWalk(s.handle, anchors: ["x"], kinds: [.parent], direction: .incoming, depth: 1)
        }
        await #expect(throws: GeniusLocusKitError.self) {
            _ = try await s.kit.boundRows(s.handle, ids: [], filter: .currentlyBelieve)
        }
    }
}
