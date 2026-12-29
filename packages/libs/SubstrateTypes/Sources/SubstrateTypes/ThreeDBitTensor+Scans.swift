// ThreeDBitTensor+Scans.swift

import Foundation

extension ThreeDBitTensor {
    // ---- Bit-sliced scans ----

    /// Find all rows where field f has value v. Each bit position
    /// reads every row once (O(rowCount) bit reads), and there are six
    /// bit positions. Returns a row mask with one bit per row, packed
    /// LSB-first, so the result is ceil(rowCount / 8) bytes. Padding bits
    /// past `rowCount` in the last byte are left set.
    public func scanFieldEquals(field: Int, value: UInt8) -> [UInt8] {
        precondition(field >= 0 && field < Self.fieldCount, "field out of range")
        precondition(value < 64, "value must fit in 6 bits")
        let maskBytes = (rowCount + 7) / 8
        var match = Array<UInt8>(repeating: 0xFF, count: maskBytes)
        for b in 0..<Self.bitsPerField {
            let bitOn = (value >> b) & 1 == 1
            for row in 0..<rowCount {
                let actual = bitSet(row: row, field: field, bit: b)
                if actual != bitOn {
                    match[row / 8] &= ~UInt8(1 << (row % 8))
                }
            }
        }
        return match
    }

    /// Enumerate the matching row indices from a scan mask.
    public func enumerateMatches(_ mask: [UInt8]) -> [Int] {
        var hits: [Int] = []
        for row in 0..<rowCount {
            if (mask[row / 8] >> (row % 8)) & 1 == 1 {
                hits.append(row)
            }
        }
        return hits
    }
}
