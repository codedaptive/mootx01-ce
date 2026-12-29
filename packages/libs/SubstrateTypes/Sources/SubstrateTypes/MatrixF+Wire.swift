// MatrixF+Wire.swift

import Foundation

extension MatrixF {
    // MARK: - Canonical wire form
    //
    // 216 × 8 bytes = 1728 bytes, all LE.

    /// Wire size in bytes: 1728.
    public static let wireBytes = cellCount * 8

    /// Appends the 1728-byte wire form (little-endian Int64 cells) to `bytes`.
    public func writeWire(into bytes: inout [UInt8]) {
        for cell in cells {
            let u = UInt64(bitPattern: cell)
            for i in 0..<8 {
                bytes.append(UInt8((u >> (i * 8)) & 0xFF))
            }
        }
    }

    /// Parses the wire form, throwing `MatrixWireError.lengthMismatch` unless
    /// `bytes` is exactly `wireBytes` long.
    public static func readWire(_ bytes: [UInt8]) throws(MatrixWireError) -> MatrixF {
        guard bytes.count == wireBytes else { throw .lengthMismatch }
        var cells = [Int64](repeating: 0, count: cellCount)
        for i in 0..<cellCount {
            var u: UInt64 = 0
            for j in 0..<8 {
                u |= UInt64(bytes[i * 8 + j]) << (j * 8)
            }
            cells[i] = Int64(bitPattern: u)
        }
        return MatrixF(cells: cells)
    }
}
