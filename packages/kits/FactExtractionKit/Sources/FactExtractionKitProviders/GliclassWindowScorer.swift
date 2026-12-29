/// The model call behind the GLiClass runtime: raw logits for one window, one
/// per label span, in label order. The CoreAI graph is one implementation;
/// tests supply fixed logits.
public protocol GliclassWindowScorer: Sendable {
    func logits(for window: GliclassWindow) async throws -> [Float]
    func unload() async
}
