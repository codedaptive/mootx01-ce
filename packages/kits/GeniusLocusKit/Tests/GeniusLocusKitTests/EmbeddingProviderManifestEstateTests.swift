// EmbeddingProviderManifestEstateTests.swift
// EmbeddingProviderManifestEstateTests: cases (b)-(e) of the embedding_provider manifest key, round-tripped through an in-memory estate.

import Testing
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import LocusKit
@testable import GeniusLocusKit

// ─────────────────────────────────────────────────────────────────────────────
// MARK: - Estate verb round-trip tests (in-memory estate)
// ─────────────────────────────────────────────────────────────────────────────

@Suite("EmbeddingProvider manifest key — estate verb round-trip", .serialized)
struct EmbeddingProviderManifestEstateTests {

    /// Open an empty in-memory estate. Pattern mirrors RecallTuningManifestTests
    /// and LaneWeights tests so the test patterns are consistent fleet-wide.
    private func openEmptyEstate(owner ownerID: String = "embed-prov-test") async throws
        -> (kit: GeniusLocusKit, handle: EstateHandle) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: ownerID)
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
        let handle = try await kit.open(storage: storage, owner: owner, now: fixedReferenceTime)
        return (kit, handle)
    }

    // (b) Absent key → nil
    // An estate that has never had embedding_provider written must return nil,
    // which is the sentinel for "use the deterministic default ensemble."
    // If this returns a non-nil value, the estate is pre-provisioned by some
    // migration path that did not exist when this test was written.
    @Test("absent embedding_provider key returns nil")
    func absentKeyReturnsNil() async throws {
        let (kit, handle) = try await openEmptyEstate(owner: "absent-embed-prov")
        let result = try await kit.provisionedEmbeddingProvider(for: handle)
        #expect(result == nil,
                "expected nil when no embedding_provider key has been provisioned")
    }

    // (c) Provision + read-back: golden pin with "apple-nl-v1"
    // The optimizer would write this after determining that the Apple NL
    // unnormalized provider improves recall on this estate. The product
    // reads it back to select the provider at open time.
    @Test("provisioned apple-nl-v1 reads back unchanged")
    func provisionAppleNLReadsBack() async throws {
        let (kit, handle) = try await openEmptyEstate(owner: "apple-nl-readback")
        try await kit.provisionEmbeddingProvider("apple-nl-v1", for: handle)
        let result = try await kit.provisionedEmbeddingProvider(for: handle)
        #expect(result == "apple-nl-v1",
                "expected provisioned model_id to survive a round-trip through the manifest")
    }

    // (c) Provision + read-back: a different model ID
    @Test("provisioned apple-nlembedding-v1 reads back unchanged")
    func provisionNLEmbeddingReadsBack() async throws {
        let (kit, handle) = try await openEmptyEstate(owner: "nlembedding-readback")
        try await kit.provisionEmbeddingProvider("apple-nlembedding-v1", for: handle)
        let result = try await kit.provisionedEmbeddingProvider(for: handle)
        #expect(result == "apple-nlembedding-v1")
    }

    // (d) Overwrite: the second provision wins
    // The optimizer may update the provider selection as the estate grows
    // or as new benchmark results arrive.
    @Test("second provision overwrites first")
    func provisionOverwrite() async throws {
        let (kit, handle) = try await openEmptyEstate(owner: "embed-prov-overwrite")
        try await kit.provisionEmbeddingProvider("apple-nlembedding-v1", for: handle)
        try await kit.provisionEmbeddingProvider("apple-nl-v1", for: handle)
        let result = try await kit.provisionedEmbeddingProvider(for: handle)
        #expect(result == "apple-nl-v1",
                "expected the second provision to win; got: \(result as Any)")
    }

    // (e) Empty-string round-trip
    // An empty string is a valid write (the verb does not reject it). Callers
    // that read "" treat it the same as nil (unknown model_id → deterministic
    // default). Storing "" must not crash or corrupt the manifest.
    @Test("empty string model_id stores and reads back as empty string")
    func emptyStringRoundTrip() async throws {
        let (kit, handle) = try await openEmptyEstate(owner: "empty-model-id")
        try await kit.provisionEmbeddingProvider("", for: handle)
        // The verb stores the raw string; provider resolution treats it as unknown.
        let result = try #require(try await kit.provisionedEmbeddingProvider(for: handle))
        #expect(result == "", "the present empty manifest value must round-trip")
    }

    // Selection round-trip for a hypothetical unknown future provider.
    // Documents that the verb is model-ID-agnostic: it stores and returns any
    // String without validation. Consumers reject unknown IDs at resolution time.
    @Test("arbitrary model_id string is preserved verbatim")
    func arbitraryModelIDPreserved() async throws {
        let (kit, handle) = try await openEmptyEstate(owner: "arbitrary-model-id")
        let modelID = "hypothetical-provider-v99"
        try await kit.provisionEmbeddingProvider(modelID, for: handle)
        let result = try await kit.provisionedEmbeddingProvider(for: handle)
        #expect(result == modelID)
    }
}
