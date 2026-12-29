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
    /// Provision the OPTIMIZER-OWNED door-selection config on an estate:
    /// a JSON object with the `scoring` field holding the winning
    /// `GLKRecallScoring` rawValue for this corpus, stored under the
    /// `"door_config"` manifest key.
    ///
    /// ## Semantics
    ///
    /// The config is optimizer-owned and product-consumed — the same
    /// benchmarker/optimizer split as `provisionLaneWeights`,
    /// `provisionRecallTuning`, and `provisionEmbeddingProvider`. The
    /// quality optimizer emits it via `quality-optimizer door-recommend`
    /// from arm-comparison evidence; the product reads it on every
    /// `moot_memory_search` call when no explicit `door` or `scoring`
    /// argument is supplied (the per-corpus static config tier).
    ///
    /// An absent key means "use the spec default (matrixAware)." No
    /// estate migration is required.
    ///
    /// - Parameters:
    ///   - config: the door config to store.
    ///   - handle: the estate handle returned by `open` or `provision`.
    /// - Throws: `GeniusLocusKitError.estateNotOpen` if `handle` is stale.
    func provisionDoorConfig(
        _ config: DoorManifest, for handle: EstateHandle
    ) async throws {
        // A recall's cached fetch never outlives this write: bumped at entry and exit.
        bumpRecallGeneration(handle)
        defer { bumpRecallGeneration(handle) }
        let estate = try estate(for: handle)
        do {
            let encoder = JSONEncoder()
            encoder.outputFormatting = [.sortedKeys]
            let data = try encoder.encode(config)
            try await estate.setMeta(
                key: GeniusLocusKit.doorConfigMetaKey,
                value: String(decoding: data, as: UTF8.self))
        } catch {
            throw remap(
                verb: "provisionDoorConfig",
                estateID: handle.estateUUID.uuidString,
                error: error)
        }
    }

    /// Read back the provisioned door-selection config, or `.default`
    /// (scoring = `.matrixAware`) when the estate carries none. Malformed
    /// JSON and unknown scoring strings both fall back to `.default` — the
    /// same fail-quiet contract `provisionedRecallTuning` applies.
    ///
    /// Delegates to `RecallDirector.provisionedDoorConfig(estate:)` — the single
    /// implementation of the manifest-key decode for this key. One seam: the
    /// director's internal method reads the key at recall time; this public method
    /// exposes the same read to callers who only have an `EstateHandle`.
    ///
    /// - Parameter handle: the estate handle returned by `open` or `provision`.
    /// - Throws: `GeniusLocusKitError.estateNotOpen` if `handle` is stale.
    func provisionedDoorConfig(for handle: EstateHandle) async throws -> DoorManifest {
        let estate = try estate(for: handle)
        return await provisionedDoorConfig(estate: estate)
    }
}
