import Foundation
import CryptoKit

public struct KGSourceAttributionSpan: Codable, Equatable, Sendable {
    public let start: Int
    public let end: Int
    public let startUTF8Byte: Int
    public let endUTF8Byte: Int
    private enum CodingKeys: String, CodingKey {
        case start, end
        case startUTF8Byte = "startUtf8Byte"
        case endUTF8Byte = "endUtf8Byte"
    }
    public init(start: Int, end: Int, startUTF8Byte: Int, endUTF8Byte: Int) {
        self.start = start; self.end = end; self.startUTF8Byte = startUTF8Byte; self.endUTF8Byte = endUTF8Byte
    }
}
