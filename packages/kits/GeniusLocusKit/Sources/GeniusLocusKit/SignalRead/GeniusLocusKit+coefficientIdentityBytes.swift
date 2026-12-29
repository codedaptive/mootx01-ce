import CorpusKit
import Foundation
import LocusKit
import QueueKit
import SynapseKit
import SubstrateTypes

extension GeniusLocusKit {
    /// The UTF-8 bytes every per-source revision of a lane hashes: each
    /// coefficient's IEEE-754 bit pattern in decimal, comma-joined across the
    /// lane's rows in order. Byte for byte the text of
    /// `rows.flatMap { $0.map { String($0.bitPattern) } }.joined(separator: ",")`,
    /// which is what every stored revision was taken over, written digit by
    /// digit instead of through a String per value (a 384-dim lane is
    /// thousands of values per source).
    static func coefficientIdentityBytes(_ rows: [[Float]]) -> [UInt8] {
        var out: [UInt8] = []
        out.reserveCapacity(rows.reduce(0) { $0 + $1.count } * 11)
        var digits = [UInt8](repeating: 0, count: 10)
        var first = true
        for row in rows {
            for value in row {
                if !first { out.append(UInt8(ascii: ",")) }
                first = false
                var bits = value.bitPattern
                if bits == 0 { out.append(UInt8(ascii: "0")); continue }
                var n = 0
                while bits > 0 { digits[n] = UInt8(bits % 10) + UInt8(ascii: "0"); bits /= 10; n += 1 }
                while n > 0 { n -= 1; out.append(digits[n]) }
            }
        }
        return out
    }
}
