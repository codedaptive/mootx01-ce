import Foundation

struct CanonicalCursor {
    private let bytes: Data
    private var offset = 0

    init(_ bytes: Data) {
        self.bytes = bytes
    }

    var isAtEnd: Bool {
        offset == bytes.count
    }

    mutating func read(count: Int) throws -> Data {
        guard count >= 0, count <= bytes.count - offset else {
            throw SecretSyncContractError.truncatedCanonicalBytes
        }
        let end = offset + count
        defer { offset = end }
        return bytes.subdata(in: offset..<end)
    }

    mutating func readUInt16() throws -> UInt16 {
        let value = try read(count: MemoryLayout<UInt16>.size)
        return value.reduce(UInt16.zero) { ($0 << 8) | UInt16($1) }
    }

    mutating func readUInt32() throws -> UInt32 {
        let value = try read(count: MemoryLayout<UInt32>.size)
        return value.reduce(UInt32.zero) { ($0 << 8) | UInt32($1) }
    }
}
