/// The model call behind `LatticeClassifierBackend`: raw logits for one
/// window, one per label span, in label order. The Core AI graph is one
/// implementation; tests supply fixed logits.
public protocol LatticeWindowScorer: Sendable {
    func logits(for window: LatticeClassifierWindow) async throws -> [Float]
    func unload() async
}
