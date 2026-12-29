// EmbeddingProviderManifestTests.swift
//
// Tests for the optimizer-owned "embedding_provider" manifest key:
// the provision/provisioned verb pair on GeniusLocusKit and the meta-key
// constant in RecallDirector.
//
// ## Coverage
//
//   (a) Meta key constant — embeddingProviderMetaKey == "embedding_provider"
//       (confirms the wire key is stable and matches the Rust twin).
//   (b) Absent key — provisionedEmbeddingProvider returns nil when the estate
//       has no embedding_provider key (the deterministic-default sentinel).
//   (c) Provision + read-back — provision a model ID, read it back unchanged.
//   (d) Overwrite — provision twice, second write wins.
//   (e) Empty-string round-trip — empty string stores and reads back as "".
//       Callers treat "" the same as nil (both mean: use deterministic default).
//
// (a) is EmbeddingProviderMetaKeyTests below; (b)-(e) are EmbeddingProviderManifestEstateTests,
// in EmbeddingProviderManifestEstateTests.swift.

import Testing
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import LocusKit
@testable import GeniusLocusKit

// ─────────────────────────────────────────────────────────────────────────────
// MARK: - Unit tests (no estate needed)
// ─────────────────────────────────────────────────────────────────────────────

@Suite("EmbeddingProvider manifest key — constant")
struct EmbeddingProviderMetaKeyTests {

    // (a) The constant must be the string "embedding_provider" — this is the
    //     wire key stored in the estate manifest table. Matches Rust twin
    //     `EstateCoordinator::EMBEDDING_PROVIDER_META_KEY`.
    @Test("embeddingProviderMetaKey is embedding_provider")
    func metaKeyValue() {
        #expect(GeniusLocusKit.embeddingProviderMetaKey == "embedding_provider")
    }

    // The three optimizer-owned manifest keys must all be distinct so they
    // key to separate manifest rows.
    @Test("embeddingProviderMetaKey is distinct from laneWeightsMetaKey")
    func distinctFromLaneWeights() {
        #expect(GeniusLocusKit.embeddingProviderMetaKey != GeniusLocusKit.laneWeightsMetaKey)
    }

    @Test("embeddingProviderMetaKey is distinct from recallTuningMetaKey")
    func distinctFromRecallTuning() {
        #expect(GeniusLocusKit.embeddingProviderMetaKey != GeniusLocusKit.recallTuningMetaKey)
    }
}
