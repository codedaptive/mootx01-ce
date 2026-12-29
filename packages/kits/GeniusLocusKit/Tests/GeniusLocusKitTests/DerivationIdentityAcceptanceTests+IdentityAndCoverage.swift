// DerivationIdentityAcceptanceTests+IdentityAndCoverage.swift
// DerivationIdentityAcceptanceTests: scope wire contract, outcome mapping, signal space, canonical identity and shape coverage (suite and fixtures declared in DerivationIdentityAcceptanceTests.swift).

import Foundation
import CorpusKit
import CorpusKitProviders
import FactExtractionKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import Testing
@testable import GeniusLocusKit

extension DerivationIdentityAcceptanceTests {

    @Test("scope identity requires its declared scope and preserves signal-space wire fields")
    func scopedIdentityWireContract() throws {
        let node = "55555555-5555-4555-8555-555555555555"
        for (kind, scope) in [(ProviderScopeKind.wing, ProviderScope.wing(node)), (.room, .room(node))] {
            let value = ScopedModelID(model: "lsa-v1", scope: scope)
            #expect(value.rawValue == "lsa-v1/\(node)")
            #expect(try ScopedModelID.parse(value.rawValue, expectedScope: kind) == value)
            #expect(try JSONDecoder().decode(ProviderScope.self, from: JSONEncoder().encode(scope)) == scope)
        }
        let estate = ScopedModelID(model: "random-indexing-v1", scope: .estate)
        #expect(estate.rawValue == "random-indexing-v1")
        #expect(try ScopedModelID.parse(estate.rawValue, expectedScope: .estate) == estate)
        for malformed in ["", "/\(node)", "lsa-v1/", "lsa-v1/\(node)/extra", "lsa-v1"] {
            #expect(throws: (any Error).self) { _ = try ScopedModelID.parse(malformed, expectedScope: .wing) }
        }
        #expect(throws: (any Error).self) { _ = try ScopedModelID.parse("lsa-v1/\(node)", expectedScope: .estate) }
        let space = SignalSpace(modelID: "lsa-v1/\(node)", generation: "basis-v1", representationID: "fp32",
            dimensions: 4, preparationID: "source-bytes-v1")
        let json = try #require(try JSONSerialization.jsonObject(with: JSONEncoder().encode(space)) as? [String: Any])
        #expect(Set(json.keys) == ["modelId", "generation", "representationId", "dimensions", "preparationId"])
        #expect(try JSONDecoder().decode(SignalSpace.self, from: JSONEncoder().encode(space)) == space)
    }

    @Test("existing fact duty outcomes map without treating rejection or unavailable providers as empty extraction")
    func existingFactOutcomeMapping() {
        let pairs: [(FactExtractionOutcome, DerivationOutcome)] = [(.completed, .completeWithResults),
            (.completedEmpty, .completeEmpty), (.notApplicable, .unsupported), (.rejected, .rejected),
            (.pending, .partial), (.partial, .partial), (.needsSubdivision, .partial),
            (.retryScheduled, .failed), (.blockedProvider, .failed)]
        for (old, expected) in pairs { #expect(FactDerivationAdapter.outcome(old) == expected) }
    }

    @Test("stored signal space describes an actually covered basis and vanishes while a new basis awaits backfill")
    func storedSignalSpaceUsesActualGeneration() async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let corpus = try await CorpusContentEngine(standaloneOn: storage,
            models: [.randomIndexing(provider: RandomIndexingProvider())])
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let model = "random-indexing-v1"
        #expect(try await corpus.storedSignalSpace(modelID: model) == nil)
        let bodies = ["Failed background tasks resume after exponential backoff.",
            "The glossary defines retry policies and delayed jobs without explaining failures.",
            "Gardening notes about tulips and soil."]
        for (index, text) in bodies.enumerated() { try await corpus.ingest(text, contentID: "p03-space-\(index)", now: now) }
        try await corpus.reindex(now: now)
        let old = try #require(try await corpus.storedSignalSpace(modelID: model))
        #expect(old.modelID == model && old.dimensions == 2048 && old.representationID == "fp32")
        let generation = try #require(await corpus.providerGenerations().first { $0.modelID == model }?.basisDigest)
        #expect(old.generation == generation && !old.generation.isEmpty)
        #expect(!old.preparationID.isEmpty)
        #expect(try await corpus.storedSignalSpace(modelID: "unregistered") == nil)
        try await CorpusDocumentStore(storage: storage).put("Retry jobs enter a maritime shipping context with cargo harbors.",
            id: "p03-population-change", now: now.addingTimeInterval(1))
        let trained = try await corpus.trainTrainableSlots(now: now.addingTimeInterval(1), force: true)
        let nextGeneration = try #require(trained[model])
        #expect(nextGeneration != old.generation)
        #expect(try await corpus.storedSignalSpace(modelID: model) == nil, "a new provider digest cannot describe old saved vectors")
        _ = try await corpus.backfillProviderCoverage(now: now.addingTimeInterval(1))
        let next = try #require(try await corpus.storedSignalSpace(modelID: model))
        #expect(next.generation == nextGeneration && next.dimensions == old.dimensions)
        #expect(next.preparationID == old.preparationID, "training changes the basis, not source preparation")
    }

    @Test("canonical source and work bytes match independent SHA-256 vectors including Unicode and escaping")
    func canonicalIdentityGoldens() throws {
        let (base, f) = try P03Fixture.load()
        for source in [base, f.unicodeIdentity] {
            #expect(source.sourceText.utf8.count == source.sourceByteCount)
            #expect(DerivationIdentity.contentDigest(source.sourceText) == source.sourceRevision.contentDigest)
            #expect(try source.sourceRevision.canonicalData() == Data(source.sourceCanonicalJSON.utf8))
            #expect(try source.sourceRevision.digest() == source.sourceDigest)
            #expect(try source.work.canonicalData() == Data(source.workCanonicalJSON.utf8))
            #expect(try source.work.digest() == source.workDigest)
        }
        let envelope = try result(base, f)
        #expect(envelope.resultDigest == f.resultGolden.digest)
        #expect(envelope.resultID == f.resultGolden.id)
        #expect(try envelope.validatesIdentity())
        #expect(DerivationIdentity.digest(namespace: "moot.derivation-result.v1",
            canonicalData: Data(f.resultGolden.canonicalJSON.utf8)) == f.resultGolden.digest)
    }

    @Test("canonical map ordering and integer timestamps are stable while null and absent remain distinct")
    func canonicalEncodingDistinctions() throws {
        struct Probe: Encodable {
            let explicitNull: Bool; let reverse: Bool
            enum Keys: String, CodingKey { case createdAt, fields, note, text }
            func encode(to encoder: any Encoder) throws {
                var c = encoder.container(keyedBy: Keys.self)
                try c.encode(Int64(1_700_000_000_123), forKey: .createdAt)
                try c.encode("路径/a \"q\" \\ end", forKey: .text)
                var fields: [String: Int] = [:]
                for key in reverse ? ["z", "a"] : ["a", "z"] { fields[key] = key == "a" ? 1 : 2 }
                try c.encode(fields, forKey: .fields)
                if explicitNull { try c.encodeNil(forKey: .note) }
            }
        }
        let absent = try DerivationIdentity.canonicalData(Probe(explicitNull: false, reverse: false))
        #expect(absent == Data("{\"createdAt\":1700000000123,\"fields\":{\"a\":1,\"z\":2},\"text\":\"路径/a \\\"q\\\" \\\\ end\"}".utf8))
        #expect(absent == (try DerivationIdentity.canonicalData(Probe(explicitNull: false, reverse: true))))
        let explicitNull = try DerivationIdentity.canonicalData(Probe(explicitNull: true, reverse: true))
        #expect(explicitNull != absent)
        #expect(String(decoding: explicitNull, as: UTF8.self).contains("\"note\":null"))
    }

    @Test("source semantics create new work while lifecycle and producer metadata do not")
    func semanticWorkIdentity() throws {
        let (source, f) = try P03Fixture.load()
        let old = source.sourceRevision
        let contentChanged = SourceRevision(estateID: old.estateID, sourceID: old.sourceID,
            contentDigest: DerivationIdentity.contentDigest(source.sourceText + " Updated."), contextRevision: old.contextRevision)
        let contextChanged = SourceRevision(estateID: old.estateID, sourceID: old.sourceID,
            contentDigest: old.contentDigest, contextRevision: old.contextRevision + "/new-attribution")
        for revision in [contentChanged, contextChanged] {
            let changed = WorkKey(sourceRevision: revision, taskID: source.work.taskID,
                semanticRecipeID: source.work.semanticRecipeID, catalogID: source.work.catalogID,
                targetPolicyRevision: source.work.targetPolicyRevision)
            #expect(try changed.digest() != source.workDigest)
        }
        let current = DerivationSourceSnapshot(revision: old, text: source.sourceText)
        let lifecycleChanged = DerivationSourceSnapshot(revision: old, text: source.sourceText, eligible: false)
        #expect(current.revision == lifecycleChanged.revision)
        #expect(try lifecycleChanged.revision.digest() == source.sourceDigest)
        let small = try result(source, f)
        let large = try DerivationResult(workKey: source.work, producerDeviceID: "other-device", packageID: "other-package",
            providerRecipeID: "other-adapter", qualityProfileID: "large-qualified", outcome: .completeWithResults,
            coverage: whole(source, f), artifactRefs: small.artifactRefs, createdAt: f.resultGolden.createdAt)
        #expect(small.workKey == large.workKey)
        #expect(small.resultID != large.resultID)
    }

    @Test("coverage requires every requested shape and never conflates negative, partial or rejected outcomes")
    func shapeCoverageAndOutcomeSeparation() throws {
        let (source, f) = try P03Fixture.load()
        for c in f.coverageCases {
            let coverage = DerivationCoverage(requestedShapeIDs: f.requestedShapeIds,
                coveredRangesByShape: c.covered.mapValues { $0.map { .init(start: $0[0], end: $0[1]) } },
                omittedRanges: c.omitted.map { .init(start: $0[0], end: $0[1]) }, complete: c.complete)
            #expect(coverage.validates(sourceUTF8ByteCount: source.sourceByteCount,
                outcome: c.complete ? .completeEmpty : .partial) == c.valid, "coverage case \(c.name)")
        }
        let values = try f.outcomes.map { try JSONDecoder().decode(DerivationOutcome.self, from: JSONEncoder().encode($0)) }
        #expect(Set(values.map(\.rawValue)).count == 7)
        // A filtered negative is a successful, complete outcome (the source was
        // judged and warrants no facts), so whole coverage validates for it.
        #expect(whole(source, f).validates(sourceUTF8ByteCount: source.sourceByteCount, outcome: .filteredNegative))
        for outcome in [DerivationOutcome.partial, .rejected, .failed, .unsupported] {
            #expect(!whole(source, f).validates(sourceUTF8ByteCount: source.sourceByteCount, outcome: outcome),
                "an incomplete or unsuccessful attempt cannot claim successful complete coverage")
        }
        let normalized = DerivationCoverage(requestedShapeIDs: ["employment", "birthday", "birthday"],
            coveredRangesByShape: ["employment": [.init(start: 0, end: 45)],
                "birthday": [.init(start: 20, end: 45), .init(start: 0, end: 30)]], complete: true)
        #expect(try result(source, f, coverage: normalized).resultDigest == f.resultGolden.digest)
    }
}
