// A source span in Unicode scalars and UTF-8 bytes.

import Foundation

/// Every offset addresses the unmodified source, never the rendered output.
public struct EvidenceSpan: Sendable, Codable, Equatable, Hashable {
    public let startScalar: Int
    public let endScalar: Int
    public let startUTF8Byte: Int
    public let endUTF8Byte: Int
    public init(startScalar: Int, endScalar: Int, startUTF8Byte: Int, endUTF8Byte: Int) {
        self.startScalar = startScalar; self.endScalar = endScalar
        self.startUTF8Byte = startUTF8Byte; self.endUTF8Byte = endUTF8Byte
    }
}
