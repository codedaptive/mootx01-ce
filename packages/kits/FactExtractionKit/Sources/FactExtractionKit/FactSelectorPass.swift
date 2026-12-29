import Foundation

/// What one selector pass produced for a record: per span, one model's
/// calibrated probability per label (the finder router), or per span its
/// list (a span-list selector).
public enum FactSelectorPass: Sendable, Equatable {
    case probabilities([[String: Double]])
    case lists([[FactTemplateFinding]])
}
