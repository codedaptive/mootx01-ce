// CorpusContentEngine+StoredSignalSpace.swift
//
// `storedSignalSpace(modelID:)`: the signal space of a covered stored FP32 generation.

import Foundation
import SynapseKit

extension CorpusContentEngine {
    /// Describe a covered stored FP32 generation using its actual payload and
    /// engine preparation identity. This metadata operation never embeds text.
    public func storedSignalSpace(modelID: String) async throws -> SignalSpace? {
        // The RI profile is the currently stored generation consumer. The
        // generation must have durable coverage for every indexed source.
        guard let profile = RIRepresentation.resolve(modelID: modelID),
              let generation = providerGenerations().first(where: { $0.modelID == modelID })?.basisDigest,
              !generation.isEmpty,
              let covered = try await coveredCount(modelID: modelID) else { return nil }
        let indexed = try await count()
        guard indexed > 0, covered == indexed,
              providerGenerations().first(where: { $0.modelID == modelID })?.basisDigest == generation else { return nil }
        return SignalSpace(modelID: modelID, generation: generation,
                           representationID: profile == .fp32_2048 ? "fp32" : "int8",
                           dimensions: profile.dimensions, preparationID: "corpus-effective-dense-text-v1")
    }
}
