import Foundation

/// A source range in the original drawer body. Both offset systems are carried
/// because Foundation strings and worker protocols do not share an implicit
/// indexing unit.
public struct FactSourceSpan: Sendable, Codable, Equatable, Hashable {
    public let start: Int
    public let end: Int
    public let startUTF8Byte: Int
    public let endUTF8Byte: Int

    public init(start: Int, end: Int, startUTF8Byte: Int, endUTF8Byte: Int) {
        self.start = start
        self.end = end
        self.startUTF8Byte = startUTF8Byte
        self.endUTF8Byte = endUTF8Byte
    }

    private enum CodingKeys: String, CodingKey {
        case start
        case end
        case startUTF8Byte = "startUtf8Byte"
        case endUTF8Byte = "endUtf8Byte"
    }
}
