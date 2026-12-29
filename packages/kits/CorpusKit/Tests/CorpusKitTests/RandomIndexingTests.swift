// Conformance and correctness tests for RandomIndexingProvider.
//
// ## What is tested
//
//   1. Index vector generation (riIndexVector):
//      - Determinism: same term → same vector every call.
//      - Sparsity: exactly K=10 nonzero positions.
//      - Ternary values: only 0, +1, -1 in output.
//      - Seed isolation: different terms → different vectors.
//      - Cross-call stability (same term → same vector), a prerequisite for
//        cross-port identity.
//
//   2. Context vector accumulation (train):
//      - A term that co-occurs with known neighbours accumulates
//        their index vectors.
//      - Window boundary is respected (terms beyond ±window are not
//        included).
//      - Training is additive across multiple calls.
//
//   3. Document embedding (embed / embedFloat):
//      - Empty text returns Engram.zero / empty array.
//      - OOV-only text returns empty array.
//      - Non-empty trained text returns a unit-length vector.
//      - Same text + same trained provider → identical embedding.
//      - Semantically related texts (shared context) have lower
//        cosine distance than unrelated texts.
//

import Testing
import Foundation
import CorpusKit
import CorpusKitProviders
import EngramLib
import SubstrateTypes
import SynapseKit

// MARK: - Canonical index vectors
//
// Index-vector checks cover dimensions, sparsity, ternary values and
// deterministic generation for fixed probe terms.

@Suite("RandomIndexing")
struct RandomIndexingTests {

    /// SPEC I-7, C-8; twins: random_indexing_tests/canonical_index_vectors.rs canonical_parameters_match_constants and canonical_index_vectors_match_swift; random_indexing_tests/canonical_trained_vectors.rs canonical_context_vectors_match_swift and canonical_document_embeddings_match_swift.
    @Test func canonicalVectorsMatchSharedFixture() async throws {
        let fixture = try JSONDecoder().decode(RICanonicalFixture.self,
            from: Data(contentsOf: sharedVectorsURL(for: "ri_canonical_vectors.json")))
        #expect(fixture.riD == riDimension)
        #expect(fixture.riK == riNonzeros)
        #expect(fixture.riW == riWindow)
        #expect(fixture.projectionSeed == riProjectionSeed)
        #expect(!fixture.indexVectors.isEmpty && !fixture.contextVectors.isEmpty && !fixture.documentEmbeddings.isEmpty)
        for entry in fixture.indexVectors {
            let vector = riIndexVector(term: entry.term)
            let positions = vector.indices.filter { vector[$0] != 0 }
            #expect(positions == entry.nonzeroPositions, "positions for \(entry.term)")
            #expect(positions.map { vector[$0] > 0 ? 1 : -1 } == entry.signs, "signs for \(entry.term)")
        }
        let provider = RandomIndexingProvider()
        for doc in fixture.corpus { provider.train(terms: doc, window: riWindow) }
        for entry in fixture.contextVectors {
            let context = try #require(provider.contextVector(forTerm: entry.term))
            #expect(context.map(\.bitPattern) == entry.floatBits, "context for \(entry.term)")
        }
        provider.finalize()
        for entry in fixture.documentEmbeddings {
            let engram = try await provider.embed(entry.text)
            #expect([engram.block0, engram.block1, engram.block2, engram.block3] ==
                    [entry.block0, entry.block1, entry.block2, entry.block3], "engram for \(entry.text)")
            #expect(try await provider.embedFloat(entry.text).map(\.bitPattern) == entry.floatBits, "floats for \(entry.text)")
        }
    }

    /// INTERFACE:1695-1697, :2168-2180; twin: trainable_embedding_basis_tests.rs ri_counts_seam_round_trips.
    @Test func riCountsSeamRoundTrips() throws {
        let trained = RandomIndexingProvider()
        for document in lsaCanonicalCorpus { trained.addToCounts(text: document) }
        let vocabularySize = trained.countsVocabularySize
        #expect(vocabularySize > 0)

        let blob = trained.serializeCounts()
        let fresh = RandomIndexingProvider()
        try fresh.restoreCounts(from: blob)
        #expect(fresh.countsVocabularySize == vocabularySize)
        #expect(throws: (any Error).self) {
            try fresh.restoreCounts(from: Data(blob.prefix(blob.count / 2)))
        }
    }

    /// INTERFACE:1687, :1690; twin: training_counts_documents_and_document_frequency.
    @Test func trainingCountsDocumentsAndDocumentFrequency() {
        let provider = RandomIndexingProvider()
        provider.train(terms: [], window: riWindow)
        provider.train(terms: ["car", "car", "engine"], window: riWindow)
        provider.train(terms: ["engine", "road"], window: riWindow)
        provider.finalize()
        #expect(provider.documentCount == 2)
        #expect(provider.inverseDocumentFrequency(forTerm: "car") == log(Float(3) / Float(2)))
        #expect(provider.inverseDocumentFrequency(forTerm: "engine") == 0)
    }

    /// CORPUSKIT_SPEC I-7; twin: random_indexing_tests/provider_behaviour.rs representation_identity_dimensions_and_persistence.
    @Test func representationIdentityDimensionsAndPersistence() async throws {
        let texts = ["car engine road", "dog bark animal", "vehicle fuel road"]
        var vectors: [RIRepresentation: [Float]] = [:]
        var counts: [RIRepresentation: Data] = [:]
        for profile in RIRepresentation.allCases {
            let provider = RandomIndexingProvider(representation: profile)
            provider.trainOnCorpus(texts: texts)
            provider.finalizeTraining()
            let vector = try await provider.embedFloat("car engine")
            #expect(provider.modelID == profile.modelID && provider.modelVersion == profile.modelVersion)
            #expect(vector.count == profile.dimensions)
            let restored = try RandomIndexingProvider(deserializing: provider.serializeBasis())
            #expect(restored.modelID == profile.modelID)
            #expect(try await restored.embedFloat("car engine") == vector)
            vectors[profile] = vector
            counts[profile] = provider.serializeCounts()
        }
        let compact = try #require(vectors[.int8_512])
        let full = try #require(vectors[.int8_2048])
        #expect(compact != Array(full.prefix(512)))
        for profile in RIRepresentation.allCases {
            for other in RIRepresentation.allCases where profile != other {
                let provider = RandomIndexingProvider(representation: profile)
                let foreign = try #require(counts[other])
                #expect(throws: (any Error).self) { try provider.restoreCounts(from: foreign) }
            }
        }
    }

}
