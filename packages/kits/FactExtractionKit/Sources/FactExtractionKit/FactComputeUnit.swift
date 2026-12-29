// The unit each fact-chain model prefers on the compute ladder
// (FACTEXTRACTIONKIT_SPEC § The compute ladder). The ladder itself, its
// placement record and its engine refusal are ModelRuntimeKit's
// (`ModelComputeLadder`, `ModelPlacements`, `ModelEngineRefusal`); this kit
// keeps only each model's preferred unit, as its configuration spells it.
//
// The spelling is the encoders' (CorpusKit `ComputePlacement.Unit`), so a
// status reader sees one vocabulary.

import Foundation

/// A compute unit a fact-chain model load asks for, in ladder order.
public enum FactComputeUnit: String, Sendable, Equatable, Codable, CaseIterable {
    /// The Neural Engine preferred.
    case neuralEngine = "neural-engine"
    /// The GPU preferred.
    case gpu
    /// The CPU only, the last rung.
    case cpu
}
