import Foundation

/// One routed entry: the span (an index into the record's spans) and the
/// finding Tiny renders on it.
public struct FactRoutedFinding: Sendable, Equatable {
    public let span: Int
    public let finding: FactTemplateFinding
    public init(span: Int, finding: FactTemplateFinding) { self.span = span; self.finding = finding }
}
