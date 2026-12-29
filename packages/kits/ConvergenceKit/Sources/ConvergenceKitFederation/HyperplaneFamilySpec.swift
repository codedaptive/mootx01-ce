// HyperplaneFamilySpec.swift
//
// HyperplaneFamilySpec: the hyperplane family two estates share in the
// pairing handshake (paper section 9.2), so their 256-bit fingerprints are
// directly comparable across the federation.

import Foundation

public struct HyperplaneFamilySpec: Sendable, Codable, Hashable {
    /// Deterministic seed used by HyperplaneFamily(seed:) to
    /// reproduce the family on both sides.
    public let seed: UInt64

    /// Dimensionality of the hyperplane family (typically 256 for
    /// the four-block fingerprint).
    ///
    /// On the wire this is an unsigned 32-bit integer (Rust declares it
    /// `u32`). `init(from:)` refuses any value outside `0...UInt32.max`, so a
    /// decoded spec always fits the wire width.
    public let dimension: Int

    public init(seed: UInt64, dimension: Int = 256) {
        self.seed = seed
        self.dimension = dimension
    }

    private enum CodingKeys: String, CodingKey {
        case seed
        case dimension
    }

    /// Decodes a spec, refusing a `dimension` outside the unsigned 32-bit
    /// range with `DecodingError.dataCorrupted`.
    ///
    /// Rust's serde refuses the same inputs because its field is `u32`. Swift
    /// declares the field `Int`, so without this check a peer-supplied `-1` or
    /// `4294967296` would decode cleanly and later reach the 4-byte wire
    /// encoding in `proposalSigningBytes`. Refusing here puts the failure at
    /// the decode boundary, before any signing bytes are computed.
    public init(from decoder: Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        let seed = try container.decode(UInt64.self, forKey: .seed)
        let dimension = try container.decode(Int.self, forKey: .dimension)
        guard dimension >= 0, dimension <= Int(UInt32.max) else {
            throw DecodingError.dataCorruptedError(
                forKey: .dimension,
                in: container,
                debugDescription: "dimension \(dimension) is outside the unsigned 32-bit range 0...4294967295"
            )
        }
        self.seed = seed
        self.dimension = dimension
    }
}
