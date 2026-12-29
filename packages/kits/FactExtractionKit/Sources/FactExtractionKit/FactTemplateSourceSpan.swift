import Foundation

public struct FactTemplateSourceSpan: Equatable, Sendable {
    public let text: String
    public let startScalar: Int
    public let endScalar: Int
    public init(text: String, startScalar: Int, endScalar: Int) { self.text=text; self.startScalar=startScalar; self.endScalar=endScalar }
}
