
import struct ContextDistillLib.ReferenceExpansionLimits
import EideticLib
import Foundation
import LocusKit
import SubstrateTypes
import SynapseKit
import EngramLib
import SubstrateKernel
import SubstrateML

extension GeniusLocusKit {
    /// D6/D7 composition + distillation shared by the consolidation act and
    /// fold-in regeneration. Returns nil only for pathological all-empty
    /// input (a cluster of blank rows).
    /// All text rendering (each large-cluster piece and the final combined
    /// rendering) runs under `renderLimits`, the per-handle limits the sweep
    /// snapshotted; the pipeline supplies only the structural fingerprint.
    internal func composeAndDistill(
        constituents: [Drawer],
        config: ConsolidationConfig,
        renderLimits: ReferenceExpansionLimits,
        distillFn: @Sendable (DistillationInput) -> DistillationOutput
    ) -> (rendering: String, fingerprint: Fingerprint256)? {
        // Preferred path (D6): combine the original contents and distill the
        // combination. Fallback (D7): oversized clusters render every
        // constituent inline with `Self.distilledRendering(of:limits:)` under
        // `renderLimits` and merge those renderings; nothing stored is read.
        // A piece whose reference expansion the limits refuse keeps its text
        // unchanged.
        // Each piece keeps its constituent's event time so sentences can be
        // mapped back to the memory they came from. The pipeline's
        // TypedDecayWeighting branch needs per-sentence timestamps — cross-
        // item clusters are exactly where type-specific decay reweights
        // features (SUBSTRATEML_SPEC § 5.24.1 TypedDecayWeighting).
        let pieces: [(text: String, timestamp: Date)]
        let separator: String
        if constituents.count > config.largeClusterFallback {
            separator = "\n"
            // Large clusters merge the inline distilled renderings instead of
            // the full bodies, so the cross-item matrix never runs over a
            // huge combined text.
            pieces = constituents.map { (Self.distilledRendering(of: $0.content, limits: renderLimits), $0.eventTime) }
        } else {
            separator = "\n\n"
            pieces = constituents.map { ($0.content, $0.eventTime) }
        }
        let combined = pieces.map(\.text).joined(separator: separator)
        let sentences = EideticLib.sentences(combined).map(String.init)
        // Per-sentence timestamps by OFFSET mapping — the sentence array is
        // segmented over the JOINED text (segmentation must not change), so
        // each sentence takes the timestamp of the piece its start falls in.
        let sentenceTimestamps = Self.sentenceTimestamps(
            sentences: sentences, pieces: pieces,
            separator: separator, combined: combined)
        let rendering: String
        let fingerprint: Fingerprint256
        if sentences.count >= 3 {
            let output = distillFn(DistillationInput(
                memoryContents: sentences,
                memoryTimestamps: sentenceTimestamps,
                clusterID: constituents[0].id,
                sourceIDs: constituents.map(\.id)))
            // Preserve the original combined document boundaries for text;
            // the sentence matrix supplies only structural math.
            rendering = Self.distilledRendering(of: combined, limits: renderLimits)
            fingerprint = output.featureFingerprint
        } else {
            rendering = Self.distilledRendering(of: combined, limits: renderLimits)
            fingerprint = DistillationPipeline.queryFingerprint(
                query: combined,
                extractFeatures: DistillationPipeline.defaultExtractor)
        }
        guard !rendering.isEmpty else { return nil }
        return (rendering, fingerprint)
    }
}
