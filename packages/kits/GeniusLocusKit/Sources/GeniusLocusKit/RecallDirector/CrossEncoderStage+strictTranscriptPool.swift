// CrossEncoderStage+strictTranscriptPool.swift — GeniusLocusKit
//
// Part of the retrieval-time cross-encoder stage; CrossEncoderStage.swift's
// header describes the stage.

import LocusKit

extension CrossEncoderStage {
    /// The hits eligible for the strict transcript recipe, in their incoming
    /// order. A hit stays only when it carries a drawer whose capture
    /// sensitivity decodes (LocusKit's `Sensitivity.failClosed(provenance:)`)
    /// to `.normal` or `.elevated` and whose content is a transcript
    /// (`TranscriptEligibility.classify` is not `.notTranscript`). The caller
    /// bounds the input to the stage pool.
    ///
    /// The Rust twin is `strict_transcript_pool`
    /// (rust/src/cross_encoder_stage/strict_transcript_pool.rs).
    static func strictTranscriptPool(_ hits: [RecallHit]) -> [RecallHit] {
        hits.filter { hit in
            guard let drawer = hit.drawer else { return false }
            // Capture provenance is independent of the current adjective
            // ceiling, so it is checked on its own. An unknown encoding
            // decodes to .secret and is refused with restricted and secret
            // sources, before any scorer sees the text.
            switch Sensitivity.failClosed(provenance: drawer.provenance) {
            case .normal, .elevated:
                return TranscriptEligibility.classify(drawer) != .notTranscript
            case .restricted, .secret:
                return false
            }
        }
    }
}
