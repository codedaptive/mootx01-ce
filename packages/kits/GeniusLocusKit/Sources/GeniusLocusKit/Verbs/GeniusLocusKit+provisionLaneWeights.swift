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
    /// Provision the OPTIMIZER-OWNED default lane weights on an estate
    /// a JSON object of lane key → signed float stored
    /// under the `lane_weights` manifest key. The RecallDirector consumes it
    /// with shape-explicit > provisioned > 1.0 precedence on every recall.
    /// The product never computes these weights — the quality optimizer is
    /// the selection brain that emits them (benchmarker/optimizer split).
    /// Keys are encoded sorted so the stored JSON is deterministic.
    ///
    /// - Throws: `GeniusLocusKitError.estateNotOpen` if `handle` is stale.
    func provisionLaneWeights(
        _ weights: [String: Float], for handle: EstateHandle
    ) async throws {
        // A recall's cached fetch never outlives this write: bumped at entry and exit.
        bumpRecallGeneration(handle)
        defer { bumpRecallGeneration(handle) }
        let estate = try estate(for: handle)
        do {
            let encoder = JSONEncoder()
            encoder.outputFormatting = [.sortedKeys]
            let data = try encoder.encode(weights)
            try await estate.setMeta(
                key: GeniusLocusKit.laneWeightsMetaKey,
                value: String(decoding: data, as: UTF8.self))
        } catch {
            throw remap(verb: "provisionLaneWeights", estateID: handle.estateUUID.uuidString, error: error)
        }
    }

    /// Read back the provisioned default lane weights, or `[:]` when the
    /// estate carries none (or the stored JSON is malformed — the same
    /// fail-quiet contract the RecallDirector applies at recall).
    ///
    /// - Throws: `GeniusLocusKitError.estateNotOpen` if `handle` is stale.
    func provisionedLaneWeights(for handle: EstateHandle) async throws -> [String: Float] {
        let estate = try estate(for: handle)
        guard let json = try? await estate.meta(key: GeniusLocusKit.laneWeightsMetaKey),
              let data = json.data(using: .utf8),
              let map = try? JSONDecoder().decode([String: Float].self, from: data)
        else { return [:] }
        return map
    }
}
