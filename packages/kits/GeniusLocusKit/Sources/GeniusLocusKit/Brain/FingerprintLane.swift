// FingerprintLane.swift
//
// The per-item structural fingerprint lane: one `distillation-features-v1`
// SynapseKit entry keyed by the SOURCE drawer id. It is a search structure,
// not a rendering — the no-inference Hamming NN substrate read by the
// structural-fingerprint recall lane (RecallDirector Lane B), by `vagueRecall`,
// and by `consolidationSweep`'s cluster detection.
//
// Writers: the encode rider (`wireCorpusRoomRollup`) after each drained batch
// and the hint-seeding path (`seedDefaultWings`) after it indexes a hint.
// Both reach `writeStructuralFingerprints`, so the lane is populated exactly
// when a drawer becomes searchable in the corpus. `consolidationSweep` writes
// the lane for the vague items it creates through the same store call.
//
// Determinism: the fingerprint is a function of (content,
// `DistillationPipeline.defaultExtractor`) only — identical content gives an
// identical lane entry.
//
// NeuronKit is NOT a GeniusLocusKit dependency; DistillationInput and
// DistillationOutput come from SubstrateML, which IS one.

import EideticLib
import Foundation
import LocusKit
import SubstrateML
import SubstrateTypes
import SynapseKit

public extension GeniusLocusKit {

    /// The fixed SynapseKit lane for structural fingerprints. Keyed by the
    /// SOURCE drawer id. The string is a storage key already written to every
    /// estate on disk, so it is never renamed.
    static var distillationLaneModelID: String { "distillation-features-v1" }

    /// The production fingerprint pipeline: the intra-item reduction with
    /// the contract-pinned default extractor. Its feature fingerprint feeds
    /// the `distillation-features-v1` lane. It renders nothing (`renderLimits`
    /// is nil); `consolidationSweep` runs this same closure over cross-item
    /// clusters, but takes its rendered text from `distilledRendering(of:limits:)`.
    static var defaultDistillFn: @Sendable (SubstrateML.DistillationInput) -> DistillationOutput {
        {
            DistillationPipeline.run(
                input: $0,
                extractFeatures: DistillationPipeline.defaultExtractor,
                intraItem: true,
                renderLimits: nil)
        }
    }

    /// Compute one drawer's structural fingerprint and replace its
    /// `distillation-features-v1` lane entry.
    ///
    /// The single-drawer form of `writeStructuralFingerprints`; see it for
    /// the construction and the failure contract.
    ///
    /// - Returns: true when a lane entry was written.
    /// - Throws: `GeniusLocusKitError.estateNotOpen` for a stale handle;
    ///   storage errors from the vector write.
    @discardableResult
    func writeStructuralFingerprint(
        handle: EstateHandle,
        drawerID: String,
        content: String,
        now: Date
    ) async throws -> Bool {
        try await writeStructuralFingerprints(
            handle: handle, drawers: [(id: drawerID, content: content)], now: now) == 1
    }

    /// Compute the structural fingerprints of a batch of drawers and replace
    /// their `distillation-features-v1` lane entries with ONE vector-store
    /// write.
    ///
    /// Items with three or more sentences take the intra-item M×|V|
    /// reduction (`defaultDistillFn`) and store its OR-reduced feature
    /// fingerprint; shorter items use the `queryFingerprint` construction
    /// over the content, the same construction recall probes with. A drawer
    /// with empty content or a zero fingerprint (no extracted features)
    /// writes nothing. VectorStore absence is non-fatal: the lane is simply
    /// dark, matching the estate's semantic-tier wiring.
    ///
    /// The batch is one `VectorStore.addVectors` call, not one `addVector`
    /// per drawer: every single-vector write pays a fixed cost against the
    /// whole resident array, so a drained batch pays it once.
    ///
    /// - Parameters:
    ///   - handle: the estate. Must be open.
    ///   - drawers: (drawer id, text content) pairs.
    ///   - now: deterministic clock, stamped into the lane entries. Passed in,
    ///     never read here.
    /// - Returns: the number of lane entries written.
    /// - Throws: `GeniusLocusKitError.estateNotOpen` for a stale handle;
    ///   storage errors from the vector write.
    @discardableResult
    func writeStructuralFingerprints(
        handle: EstateHandle,
        drawers: [(id: String, content: String)],
        now: Date
    ) async throws -> Int {
        _ = try estate(for: handle)
        guard let vectorStore = vectorStores[handle] else { return 0 }

        var entries: [(itemID: String, engram: Fingerprint256)] = []
        entries.reserveCapacity(drawers.count)
        for drawer in drawers where !drawer.content.isEmpty {
            let fingerprint = Self.structuralFingerprint(drawerID: drawer.id, content: drawer.content)
            guard fingerprint != .zero else { continue }
            entries.append((itemID: drawer.id, engram: fingerprint))
        }
        guard !entries.isEmpty else { return 0 }

        // addVectors upserts on (itemID, modelID): a re-indexed drawer
        // replaces its entry rather than accumulating one per encode.
        try await vectorStore.addVectors(
            entries,
            modelID: Self.distillationLaneModelID,
            modelVersion: "1",
            filedAt: now)
        return entries.count
    }

    /// The structural fingerprint of one drawer's content.
    static func structuralFingerprint(drawerID: String, content: String) -> Fingerprint256 {
        // Same segmenter the corpus Chunker uses, so the reduction units are
        // consistent with the dense index.
        let sentences = EideticLib.sentences(content).map(String.init)
        if sentences.count >= 3 {
            // memoryTimestamps stays nil ON PURPOSE: one item's sentences
            // share the item's single timestamp — equal ages make
            // TypedDecayWeighting's weights cancel in the normalizer
            // (wdf ≡ df), so threading the timestamp is a mathematical no-op.
            // The decay branch is live in the CROSS-ITEM path
            // (`consolidationSweep`), which renders through distilledRendering.
            return defaultDistillFn(SubstrateML.DistillationInput(
                memoryContents: sentences,
                memoryTimestamps: nil,
                clusterID: drawerID,
                sourceIDs: [drawerID])).featureFingerprint
        }
        // With fewer than three units every feature has df = 1, every
        // pairwise PMI is 0 and the coherence graph fragments, so the
        // short item takes the probe construction instead.
        return DistillationPipeline.queryFingerprint(
            query: content,
            extractFeatures: DistillationPipeline.defaultExtractor)
    }
}
