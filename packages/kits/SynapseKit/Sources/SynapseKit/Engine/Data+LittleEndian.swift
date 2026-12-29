import Foundation

// MARK: - Data little-endian helpers

extension Data {
    mutating func appendLE16(_ v: UInt16) {
        append(UInt8(v & 0xFF))
        append(UInt8((v >> 8) & 0xFF))
    }
    mutating func appendLE32(_ v: UInt32) {
        append(UInt8(v & 0xFF))
        append(UInt8((v >> 8)  & 0xFF))
        append(UInt8((v >> 16) & 0xFF))
        append(UInt8((v >> 24) & 0xFF))
    }
    mutating func appendLE64(_ v: UInt64) {
        append(UInt8(v & 0xFF))
        append(UInt8((v >> 8)  & 0xFF))
        append(UInt8((v >> 16) & 0xFF))
        append(UInt8((v >> 24) & 0xFF))
        append(UInt8((v >> 32) & 0xFF))
        append(UInt8((v >> 40) & 0xFF))
        append(UInt8((v >> 48) & 0xFF))
        append(UInt8((v >> 56) & 0xFF))
    }

    func readLE16(at offset: Int) -> UInt16 {
        let b0 = UInt16(self[offset])
        let b1 = UInt16(self[offset + 1])
        return b0 | (b1 << 8)
    }
    func readLE32(at offset: Int) -> UInt32 {
        let b0 = UInt32(self[offset])
        let b1 = UInt32(self[offset + 1])
        let b2 = UInt32(self[offset + 2])
        let b3 = UInt32(self[offset + 3])
        return b0 | (b1 << 8) | (b2 << 16) | (b3 << 24)
    }
    func readLE64(at offset: Int) -> UInt64 {
        let b0 = UInt64(self[offset])
        let b1 = UInt64(self[offset + 1])
        let b2 = UInt64(self[offset + 2])
        let b3 = UInt64(self[offset + 3])
        let b4 = UInt64(self[offset + 4])
        let b5 = UInt64(self[offset + 5])
        let b6 = UInt64(self[offset + 6])
        let b7 = UInt64(self[offset + 7])
        return b0 | (b1 << 8) | (b2 << 16) | (b3 << 24)
             | (b4 << 32) | (b5 << 40) | (b6 << 48) | (b7 << 56)
    }
}
