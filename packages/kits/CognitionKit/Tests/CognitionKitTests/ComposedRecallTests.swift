// ComposedRecallTests.swift
//
// The composed-recall executor (Sources/CognitionKit/ComposedRecall.swift)
// over the GeniusLocusKit Part 2 fixture
// (GeniusLocusKit/Tests/Conformance/composed_recall_vectors.json), case for
// case with the Rust twin rust/tests/composed_recall/shared_cases.rs. The configurations,
// filters and expected results are the shared file
// Fixtures/composed_recall_cases.json, decoded by both ports.
//
// The estate is seeded as the GLK verb tests seed it: every fixture drawer is
// captured once into its wing and room (so the node tree resolves its
// placement) and re-filed under its fixed id, event time and lineage; the
// temporary capture is expunged, and a drawer the fixture marks superseded is
// moved there by the supersede transition. Tunnels are written straight to
// the store (the tombstoned one first). Span rows are written under the
// fixture model and read through a fixed query encoder, so no model runs;
// BM25 reads an attached CorpusKit engine over the estate's own storage, which
// indexed every fixture drawer from the estate under its fixed id.
//
// Over 150 lines: the suite's one estate seeding; its tests are the
// ComposedRecallTests+Wire and +SharedCases extensions.

import Foundation
import CorpusKit
import CorpusKitProviders
@testable import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import SynapseKit
import Testing
@testable import CognitionKit
@testable import GeniusLocusKit

// Not serialized: the executor only reads the seeded estates (its gather
// recalls are `.internal`, which write no trace rows), so the shared cases run
// in parallel over the same two estates.
@Suite("ComposedRecall executor (shared fixture)")
struct ComposedRecallTests {

    struct Seeded: Sendable {
        let kit: GeniusLocusKit
        let handle: EstateHandle
        let fixture: EstateFixture
    }

    // ComposedRecall only reads these estates. Each span-registration state
    // is seeded once and shared by every case that needs it; a case loads
    // only its own state. A Task makes concurrent first access share the same
    // initialization.
    static let withSpan = Task { try await seed(span: true) }
    static let withoutSpan = Task { try await seed(span: false) }

    /// Build the fixture estate; `span` registers the span source.
    private static func seed(span withSpan: Bool) async throws -> Seeded {
        let fixture = try EstateFixture.load()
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
                sensitivity: spec.sensitivity == "restricted" ? .restricted : .normal, wing: spec.wing), now: now)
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
                label: spec.kind, kind: EstateFixture.kind(spec.kind), addedBy: "composed-fixture",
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

        let corpus = try await CorpusContentEngine(
            storage: storage,
            configuration: CorpusContentConfiguration(mode: .attached, indexUnit: .wholeContent),
            source: LocusDrawerCorpusContentSource(estate: estate),
            models: [.randomIndexing(provider: RandomIndexingProvider())])
        for spec in fixture.drawers { try await corpus.indexContent(id: spec.id, now: now) }
        try await corpus.reindex(now: now)
        try await kit.registerCorpus(corpus, for: handle)
        if withSpan {
            await kit.registerSpanRerank(
                FixedQueryEncoder(modelID: fixture.model_id, vector: fixture.verbs.span_query_vector),
                spanVectors: SynapseSpanVectorReader(store: vectors), for: handle)
        }
        return Seeded(kit: kit, handle: handle, fixture: fixture)
    }

    /// The case's filter: currently-believed rows (plus superseded ones when
    /// asked), bounded before `event_before` when set.
    func filter(_ spec: Cases.FilterSpec, _ fixture: EstateFixture) -> LocusKit.Filter {
        let state: LocusKit.Filter = spec.admit_superseded
            ? .any([.currentlyBelieve, .state(.superseded)]) : .currentlyBelieve
        guard let before = spec.event_before else { return state }
        return .all([state, .eventBefore(fixture.time(before))])
    }
}
