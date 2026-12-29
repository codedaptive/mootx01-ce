import Foundation

/// Byte-wise reads avoid alignment requirements. Lengths and entry counts are
/// checked against the remaining input before slicing or growing decoded arrays.
struct AccountingFrameReader {
    private let bytes: Data
    private var offset: Int

    init(_ bytes: Data) {
        self.bytes = bytes
        self.offset = bytes.startIndex
    }

    private mutating func take(_ count: Int) throws -> Data {
        guard count <= bytes.endIndex - offset else {
            throw CorpusKitError.decodingFailure("Truncated accounting frame")
        }
        let end = offset + count
        defer { offset = end }
        return bytes.subdata(in: offset..<end)
    }

    mutating func header(_ magic: String) throws {
        guard try take(5) == Data((magic + "\u{1}").utf8) else {
            throw CorpusKitError.decodingFailure("Unsupported accounting frame magic or version")
        }
    }

    private mutating func length() throws -> Int {
        var value: UInt32 = 0
        for (index, byte) in try take(4).enumerated() {
            value |= UInt32(byte) << (index * 8)
        }
        guard let length = Int(exactly: value) else {
            throw CorpusKitError.decodingFailure("Accounting frame length exceeds address space")
        }
        return length
    }

    mutating func count(minimumEntryBytes: Int) throws -> Int {
        let count = try length()
        guard count <= (bytes.endIndex - offset) / minimumEntryBytes else {
            throw CorpusKitError.decodingFailure("Accounting entry count exceeds frame body")
        }
        return count
    }

    mutating func counter() throws -> Int64 {
        var value: UInt64 = 0
        for (index, byte) in try take(8).enumerated() {
            value |= UInt64(byte) << (index * 8)
        }
        return Int64(bitPattern: value)
    }

    mutating func field() throws -> Data {
        try take(length())
    }

    mutating func text() throws -> String {
        guard let text = String(data: try field(), encoding: .utf8) else {
            throw CorpusKitError.decodingFailure("Invalid UTF-8 accounting identity")
        }
        return text
    }

    func finish() throws {
        guard offset == bytes.endIndex else { throw CorpusKitError.decodingFailure("Trailing accounting frame bytes") }
    }
}
