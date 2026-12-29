import Foundation

// MARK: - Recall variants

/// Behavior variant for the Recall mode. Each variant maps to a default
/// `PackagerAnswerMode` for `moot_memory_search` calls in this session.
///
/// Per-call `answer` arg always overrides the variant default (most specific wins).
public enum RecallVariant: String, CaseIterable, Sendable {
    /// answer:"auto" — server picks response level by confidence gate.
    case auto   = "Auto"
    /// answer:"never" — rows only. Default.
    case rows   = "Rows"
    /// answer:"always" — compose answer block + rows.
    case answer = "Answer"

    /// The `PackagerAnswerMode` rawValue this variant corresponds to.
    /// Used to inject the session default into `moot_memory_search` decode.
    var answerModeRawValue: String {
        switch self {
        case .auto:   return "auto"
        case .rows:   return "never"
        case .answer: return "always"
        }
    }
}
