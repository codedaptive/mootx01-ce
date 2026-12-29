import Foundation
import MootProductIdentity
import IntellectusLib
import OSLog
import CryptoKit
import CorpusKit
import EngramLib
import FactExtractionKit
import LocusKit
import PersistenceKit
import SynapseKit
import SubstrateTypes

public extension GeniusLocusKit {
    /// Provision the OPTIMIZER-OWNED embedding-provider selection on an estate:
    /// a plain string holding the `EmbeddingProvider.modelID` of the provider
    /// the Corpus ensemble should use for this estate, stored under the
    /// `"embedding_provider"` manifest key.
    ///
    /// ## Semantics
    ///
    /// The selection is optimizer-owned and product-consumed — the same
    /// benchmarker/optimizer split as `provisionLaneWeights` and
    /// `provisionRecallTuning`. The product reads the key when constructing
    /// the estate's Corpus ensemble; it never computes or modifies the
    /// selection.
    ///
    /// An absent key means "use the deterministic default ensemble
    /// (RI and LSA, both always on)." No estate migration is required.
    ///
    /// ## Provider model ID contract
    ///
    /// The value stored here is the `EmbeddingProvider.modelID` string, e.g.
    /// `"apple-nl-v1"` or `"apple-nlembedding-v1"`. The Corpus consumer maps
    /// it back to a concrete `EmbeddingModel` case at open time. Unknown
    /// model IDs are ignored (fail-quiet, fallback to deterministic ensemble).
    ///
    /// - Parameters:
    ///   - modelID: the `EmbeddingProvider.modelID` to store.
    ///   - handle: the estate handle returned by `open` or `provision`.
    /// - Throws: `GeniusLocusKitError.estateNotOpen` if `handle` is stale.
    func provisionEmbeddingProvider(
        _ modelID: String, for handle: EstateHandle
    ) async throws {
        // A recall's cached fetch never outlives this write: bumped at entry and exit.
        bumpRecallGeneration(handle)
        defer { bumpRecallGeneration(handle) }
        let estate = try estate(for: handle)
        do {
            // The value is a plain string, not JSON — no encoder needed.
            // An empty modelID is written as-is; consumers treat unknown IDs
            // as absent (fall through to the deterministic ensemble default).
            try await estate.setMeta(
                key: GeniusLocusKit.embeddingProviderMetaKey,
                value: modelID)
        } catch {
            throw remap(verb: "provisionEmbeddingProvider", estateID: handle.estateUUID.uuidString, error: error)
        }
    }

    /// Read back the provisioned embedding-provider model ID, or `nil` when
    /// the estate carries none. `nil` means "use the deterministic default
    /// ensemble" — the caller decides what to do with it.
    ///
    /// Unlike `provisionedRecallTuning`, there is no typed struct to decode:
    /// the manifest stores a raw `String` (the `EmbeddingProvider.modelID`)
    /// and callers map it to a concrete provider themselves. This keeps the
    /// manifest reader lean and avoids a decoding dependency between
    /// GeniusLocusKit and CorpusKit's provider registry.
    ///
    /// - Parameter handle: the estate handle returned by `open` or `provision`.
    /// - Throws: `GeniusLocusKitError.estateNotOpen` if `handle` is stale.
    ///
    /// `package` rather than internal so the migration capsule (a
    /// sibling module) can read the key.
    package func provisionedEmbeddingProvider(for handle: EstateHandle) async throws -> String? {
        let estate = try estate(for: handle)
        // meta(key:) returns nil when the key is absent; an empty string
        // stored by a previous call is returned as "". Callers treat "" the
        // same as nil (unknown → deterministic default).
        return try? await estate.meta(key: GeniusLocusKit.embeddingProviderMetaKey)
    }
}
