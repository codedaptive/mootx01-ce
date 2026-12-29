import FactExtractionKit
import ModelRuntimeKit

extension FactExtractionError {
    /// The Tiny client's error for a failure of the mootai child
    /// (FACTEXTRACTIONKIT_SPEC § The Tiny extractor over the child): a child
    /// that cannot start, or a start refused by an unreaped previous child, is
    /// `unavailable` with its text, so the work stays queued; the child's own
    /// error answer is mapped by its wire code (`fromWire`: `waiting` and
    /// `modelOff` are `unavailable`); the rest keep their kind.
    init(mootAI failure: MootAIFailure) {
        switch failure {
        case .previousChildNotExited, .unavailable: self = .unavailable(failure.description)
        case .inferenceFailed(let message): self = .inferenceFailed(message)
        case .malformedResponse(let message): self = .malformedResponse(message)
        case .timedOut(let message): self = .timedOut(message)
        case .answered(let code, let message): self = .fromWire(code: code, message: message)
        }
    }
}
