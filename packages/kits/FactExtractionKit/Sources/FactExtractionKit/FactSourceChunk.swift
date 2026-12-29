import Foundation

/// One source-exact model input and its offsets in the original drawer body.
public struct FactSourceChunk: Sendable, Equatable {
    public let text: String
    public let span: FactSourceSpan

    public init(text: String, span: FactSourceSpan) {
        self.text = text
        self.span = span
    }
}
