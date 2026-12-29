// Hyperplane.swift

import Foundation

/// A single ±1-valued hyperplane of arbitrary bit-length, encoded
/// as two bitmasks. `positiveMask` has a 1 wherever the
/// hyperplane has +1; `negativeMask` has a 1 wherever the
/// hyperplane has −1; both have 0 elsewhere.
public struct Hyperplane: Sendable, Codable, Equatable {
    /// Bit `i` is set where the hyperplane has +1 at coordinate `i`.
    public let positiveMask: [UInt64]
    /// Bit `i` is set where the hyperplane has -1 at coordinate `i`.
    public let negativeMask: [UInt64]
    /// Number of meaningful coordinates. The masks may hold more bits.
    public let bitLength: Int

    /// Creates a plane. Traps unless the two masks have equal length and
    /// cover `bitLength` bits.
    public init(positiveMask: [UInt64], negativeMask: [UInt64],
                bitLength: Int) {
        precondition(positiveMask.count == negativeMask.count,
                     "positive and negative masks must have equal length")
        precondition(positiveMask.count * 64 >= bitLength,
                     "mask length must cover bitLength")
        self.positiveMask = positiveMask
        self.negativeMask = negativeMask
        self.bitLength = bitLength
    }

    private enum CodingKeys: String, CodingKey {
        case positiveMask, negativeMask, bitLength
    }

    /// Decodes a stored plane. Refuses masks of unequal length, a negative
    /// `bitLength`, or masks too short to cover `bitLength` with
    /// `DecodingError.dataCorrupted` instead of trapping.
    public init(from decoder: Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        let positiveMask = try container.decode([UInt64].self, forKey: .positiveMask)
        let negativeMask = try container.decode([UInt64].self, forKey: .negativeMask)
        let bitLength = try container.decode(Int.self, forKey: .bitLength)
        guard positiveMask.count == negativeMask.count else {
            throw DecodingError.dataCorruptedError(
                forKey: .negativeMask, in: container,
                debugDescription: "positiveMask and negativeMask must have equal length")
        }
        guard bitLength >= 0 else {
            throw DecodingError.dataCorruptedError(
                forKey: .bitLength, in: container,
                debugDescription: "bitLength must not be negative")
        }
        // An overflowing bit capacity exceeds every Int, so it covers bitLength.
        let (capacity, overflow) = positiveMask.count.multipliedReportingOverflow(by: 64)
        guard overflow || capacity >= bitLength else {
            throw DecodingError.dataCorruptedError(
                forKey: .bitLength, in: container,
                debugDescription: "masks must cover bitLength")
        }
        self.positiveMask = positiveMask
        self.negativeMask = negativeMask
        self.bitLength = bitLength
    }

    /// Computes `sign(<v, h>)` for binary `v`. Returns true if
    /// the dot product is strictly positive, false otherwise.
    /// Ties (dot product == 0) resolve to false. This type does not
    /// measure how often ties occur, so their rate is not established here.
    @inlinable
    public func sign(over v: [UInt64]) -> Bool {
        precondition(v.count == positiveMask.count,
                     "input must match hyperplane mask length")
        var pos: Int = 0
        var neg: Int = 0
        for i in 0..<v.count {
            pos &+= (v[i] & positiveMask[i]).nonzeroBitCount
            neg &+= (v[i] & negativeMask[i]).nonzeroBitCount
        }
        return pos > neg
    }
}
