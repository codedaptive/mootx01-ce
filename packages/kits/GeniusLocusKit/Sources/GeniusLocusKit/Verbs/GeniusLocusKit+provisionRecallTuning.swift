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
    /// Provision the OPTIMIZER-OWNED recall-tuning envelope on an estate:
    /// a JSON object with the four recall knobs (`rrf_k`, `mmr_lambda`,
    /// `rrf_bm25_weight`, `rrf_vector_weight`) stored under the
    /// `"recall_tuning"` manifest key. The HybridRecall consumer reads it
    /// with caller-explicit > provisioned > spec-default precedence.
    /// The product never computes these values — the quality optimizer is
    /// the selection brain that emits them (benchmarker/optimizer split).
    /// Keys are encoded sorted so the stored JSON is deterministic.
    ///
    /// - Parameters:
    ///   - tuning: the recall-tuning envelope to store.
    ///   - handle: the estate handle returned by `open` or `provision`.
    /// - Throws: `GeniusLocusKitError.estateNotOpen` if `handle` is stale.
    func provisionRecallTuning(
        _ tuning: RecallTuningManifest, for handle: EstateHandle
    ) async throws {
        // A recall's cached fetch never outlives this write: bumped at entry and exit.
        bumpRecallGeneration(handle)
        defer { bumpRecallGeneration(handle) }
        let estate = try estate(for: handle)
        do {
            let encoder = JSONEncoder()
            encoder.outputFormatting = [.sortedKeys]
            let data = try encoder.encode(tuning)
            try await estate.setMeta(
                key: GeniusLocusKit.recallTuningMetaKey,
                value: String(decoding: data, as: UTF8.self))
        } catch {
            throw remap(verb: "provisionRecallTuning", estateID: handle.estateUUID.uuidString, error: error)
        }
    }

    /// Read back the provisioned recall-tuning envelope, or `.default` when
    /// the estate carries none (or the stored JSON is malformed — same
    /// fail-quiet contract the RecallDirector applies at recall).
    ///
    /// - Parameter handle: the estate handle returned by `open` or `provision`.
    /// - Throws: `GeniusLocusKitError.estateNotOpen` if `handle` is stale.
    func provisionedRecallTuning(for handle: EstateHandle) async throws -> RecallTuningManifest {
        let estate = try estate(for: handle)
        guard let json = try? await estate.meta(key: GeniusLocusKit.recallTuningMetaKey),
              let data = json.data(using: .utf8),
              let tuning = try? JSONDecoder().decode(RecallTuningManifest.self, from: data)
        else { return .default }
        return tuning
    }
}
