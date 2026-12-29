// MerkleHash.swift
//
// Public hash pipeline for the Merkle content-integrity tree.
//
// Three functions: leaf (drawer content + vectors), interior (subtree of
// children), tombstone (expunged payload). All three use SubstrateKernel's
// SHA256.hash — no new hash implementation.
//
// Domain-separated by MerkleDomain tags (0x00 leaf, 0x01 interior,
// 0x02 tombstone) prepended before hashing, so a leaf hash can never
// collide with or be substituted for an interior hash.
//
// The canonical byte encoding for leaf payloads is shared with
// KeyedCommitment (§17): one encoding, two uses — the content hash
// and the keyed commitment are computed from the same byte sequence
// with different domain tags.
//
// Kept whole past 150 lines: `interior`, `tombstone` and `canonicalLeafBytes`
// share the private `uuidBytes`, `appendU64BE` and `appendU32BE`; splitting
// them would widen their access.

import Foundation
import SubstrateTypes
import SubstrateKernel

/// Public hash pipeline for the Merkle content-integrity tree.
///
/// All three functions are deterministic. The hash function is
/// SubstrateKernel's SHA256, conformance-gated against NIST FIPS 180-4 vectors.
public enum MerkleHash {

    // MARK: - Interior hash

    /// Hash a node's children into a MerkleRoot.
    ///
    /// Children are sorted by UUID ascending (lexicographic over the
    /// 16-byte big-endian representation) to make the roll-up
    /// independent of write order.
    ///
    /// - Parameter childHashes: Pairs of (child UUID, child ContentHash).
    /// - Returns: The SHA-256 Merkle root. Returns `MerkleRoot.empty`
    ///   when childHashes is empty.
    public static func interior(
        childHashes: [(UUID, ContentHash)]
    ) -> MerkleRoot {
        if childHashes.isEmpty {
            return MerkleRoot.empty
        }

        // Sort by UUID ascending — lexicographic over 16-byte BE.
        let sorted = childHashes.sorted { a, b in
            uuidBytes(a.0).lexicographicallyPrecedes(uuidBytes(b.0))
        }

        var payload: [UInt8] = [MerkleDomain.interior]
        for (_, hash) in sorted {
            payload.append(contentsOf: hash.bytes)
        }
        return MerkleRoot(bytes: SHA256.hash(payload))
    }

    /// Hash a node's child MerkleRoots into a parent MerkleRoot.
    ///
    /// Used at wing and estate levels where children already carry
    /// MerkleRoots (not ContentHashes). Same domain tag and sort order
    /// as the ContentHash overload — the hash is over the raw 32-byte
    /// values regardless of type wrapper.
    ///
    /// - Parameter childRoots: Pairs of (child UUID, child MerkleRoot).
    /// - Returns: The SHA-256 Merkle root. Returns `MerkleRoot.empty`
    ///   when childRoots is empty.
    public static func interior(
        childRoots: [(UUID, MerkleRoot)]
    ) -> MerkleRoot {
        if childRoots.isEmpty {
            return MerkleRoot.empty
        }

        let sorted = childRoots.sorted { a, b in
            uuidBytes(a.0).lexicographicallyPrecedes(uuidBytes(b.0))
        }

        var payload: [UInt8] = [MerkleDomain.interior]
        for (_, root) in sorted {
            payload.append(contentsOf: root.bytes)
        }
        return MerkleRoot(bytes: SHA256.hash(payload))
    }

    // MARK: - Tombstone hash

    /// Hash a tombstoned drawer into a ContentHash.
    ///
    /// Canonical format: MerkleDomain.tombstone (0x02) + drawer id 16B BE.
    /// No content, no vectors — they are destroyed by expunge.
    ///
    /// - Parameter drawerId: The drawer's UUID.
    /// - Returns: The SHA-256 tombstone hash for this specific drawer.
    public static func tombstone(drawerId: UUID) -> ContentHash {
        var payload: [UInt8] = [MerkleDomain.tombstone]
        payload.append(contentsOf: uuidBytes(drawerId))
        return ContentHash(bytes: SHA256.hash(payload))
    }

    // MARK: - Canonical byte encoding (shared with KeyedCommitment)

    /// Build the canonical leaf payload bytes.
    ///
    /// Shared between MerkleHash.leaf (domain tag 0x00) and
    /// KeyedCommitment.commit (domain tag 0x03) — one encoding,
    /// two uses. Vector identity (modelID + vectorIndex) is written into the
    /// preimage before the float payload, binding the vector's provenance to
    /// the hash. Without this, swapping vectors of the same dimension would
    /// not change the leaf hash.
    ///
    /// Vectors sort by (modelID ascending by UTF-8 bytes, vectorIndex ascending).
    /// Model IDs are not NFC-normalised.
    /// Per-vector layout:
    ///   u32 BE modelID-length | modelID UTF-8 bytes | u32 BE vectorIndex |
    ///   u32 BE float-count | IEEE-754 LE floats
    static func canonicalLeafBytes(
        drawerId: UUID,
        content: [UInt8],
        vectors: [MerkleVectorInput],
        domainTag: UInt8
    ) -> [UInt8] {
        var bytes: [UInt8] = [domainTag]

        // Drawer id: 16 bytes big-endian UUID.
        bytes.append(contentsOf: uuidBytes(drawerId))

        // Content: u64 BE length prefix + raw bytes.
        appendU64BE(&bytes, UInt64(content.count))
        bytes.append(contentsOf: content)

        // Vectors: sorted by (modelID ascending by UTF-8 bytes, vectorIndex ascending).
        // String `<` and `!=` use Unicode canonical equivalence: "\u{E9}" and
        // "e\u{301}" compare equal. Compare their UTF-8 bytes instead to match
        // Rust and the modelID bytes written into the preimage (SPEC § 5.4).
        let sorted = vectors.sorted { a, b in
            if !a.modelID.utf8.elementsEqual(b.modelID.utf8) {
                return a.modelID.utf8.lexicographicallyPrecedes(b.modelID.utf8)
            }
            return a.vectorIndex < b.vectorIndex
        }

        // u32 BE count prefix: number of vectors.
        appendU32BE(&bytes, UInt32(sorted.count))

        for vec in sorted {
            // Identity is written BEFORE floats so that substituting a
            // different model's embedding changes the hash.
            // modelID: u32 BE length prefix + UTF-8 bytes.
            let modelIDBytes = Array(vec.modelID.utf8)
            appendU32BE(&bytes, UInt32(modelIDBytes.count))
            bytes.append(contentsOf: modelIDBytes)
            // vectorIndex: u32 BE (multi-vector slot; 0 for single-vector models).
            appendU32BE(&bytes, vec.vectorIndex)
            // Float payload: u32 BE float count, then IEEE-754 LE floats.
            appendU32BE(&bytes, UInt32(vec.floats.count))
            for f in vec.floats {
                // IEEE-754 single-precision bit pattern, written little-endian on
                // every host (`littleEndian` fixes the byte order before append).
                var le = f.bitPattern.littleEndian
                withUnsafeBytes(of: &le) { bytes.append(contentsOf: $0) }
            }
        }

        return bytes
    }

    // MARK: - Helpers

    /// Extract UUID as 16 bytes in big-endian (RFC 4122) order.
    private static func uuidBytes(_ uuid: UUID) -> [UInt8] {
        withUnsafeBytes(of: uuid.uuid) { Array($0) }
    }

    private static func appendU64BE(_ buf: inout [UInt8], _ value: UInt64) {
        for shift in stride(from: 56, through: 0, by: -8) {
            buf.append(UInt8((value >> shift) & 0xFF))
        }
    }

    private static func appendU32BE(_ buf: inout [UInt8], _ value: UInt32) {
        for shift in stride(from: 24, through: 0, by: -8) {
            buf.append(UInt8((value >> shift) & 0xFF))
        }
    }
}
