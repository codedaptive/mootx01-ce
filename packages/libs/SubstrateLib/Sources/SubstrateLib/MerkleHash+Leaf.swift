// MerkleHash+Leaf.swift
//
// `MerkleHash.leaf`, the drawer content hash.

import Foundation
import SubstrateTypes
import SubstrateKernel

extension MerkleHash {
    // MARK: - Leaf hash

    /// Hash a drawer's content and vectors into a ContentHash.
    ///
    /// Canonical byte format:
    /// - MerkleDomain.leaf (0x00)
    /// - drawer id: 16 bytes big-endian UUID
    /// - content: u64 BE length prefix + UTF-8 bytes
    /// - vectors: u32 BE count prefix, then each vector sorted by
    ///   (modelID ascending by UTF-8 bytes, vectorIndex ascending) with per-vector layout:
    ///   u32 BE modelID-length | modelID UTF-8 bytes | u32 BE vectorIndex |
    ///   u32 BE float-count | IEEE-754 LE floats
    ///
    /// Vector identity (modelID + vectorIndex) is hashed before the float
    /// payload, so substituting a vector from another model or slot changes
    /// the hash.
    ///
    /// - Parameters:
    ///   - drawerId: The drawer's UUID.
    ///   - content: UTF-8 content bytes (caller is responsible for NFC).
    ///   - vectors: Vector inputs, sorted and serialized per the layout above.
    /// - Returns: The SHA-256 content hash.
    public static func leaf(
        drawerId: UUID,
        content: [UInt8],
        vectors: [MerkleVectorInput]
    ) -> ContentHash {
        let payload = canonicalLeafBytes(
            drawerId: drawerId,
            content: content,
            vectors: vectors,
            domainTag: MerkleDomain.leaf
        )
        return ContentHash(bytes: SHA256.hash(payload))
    }
}
