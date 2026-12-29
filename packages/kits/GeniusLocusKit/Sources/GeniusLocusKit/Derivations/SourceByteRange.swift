import Foundation

public struct SourceByteRange: Codable, Sendable, Hashable {
    public let start: Int
    public let end: Int
    public init(start: Int, end: Int) { self.start = start; self.end = end }
}
