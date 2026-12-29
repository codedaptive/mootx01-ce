import Foundation

/// Which escalation stage produced the final result.
public enum WalkStage: String, Sendable, Equatable, Codable {
    /// Stage 1: ShapedRecall with the "session_hybrid" preset.
    case stage1SessionHybrid = "stage1_session_hybrid"
    /// Stage 2: PreciseRecall with "hamming+text" composition.
    case stage2PreciseHamming = "stage2_precise_hamming"
}
