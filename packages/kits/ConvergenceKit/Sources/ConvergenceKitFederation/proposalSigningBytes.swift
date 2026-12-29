// proposalSigningBytes.swift
//
// proposalSigningBytes(_:): the canonical bytes of a PairingProposal that the
// pairing handshake signs and verifies.

import Foundation

/// Canonical byte encoding of a `PairingProposal` for signing and verification.
///
/// Layout (all integers little-endian):
///   proposerPublicKey  (32 bytes, Ed25519 pubkey raw)
///   proposedFamily.seed       (8 bytes: LE u64)
///   proposedFamily.dimension  (4 bytes: LE u32)
///   nonce              (variable)
///
/// The layout is a wire contract. Both sides MUST produce the same bytes, so
/// byte widths and field ordering are fixed.
///
/// Note: `HyperplaneFamilySpec.dimension` is `Int` in Swift and a `u32` on the
/// wire. A spec that came through `Decodable` always fits, because
/// `HyperplaneFamilySpec.init(from:)` refuses anything outside `0...UInt32.max`.
/// A spec built directly with `init(seed:dimension:)` can hold any `Int`; this
/// function never traps on it and keeps the low 32 bits (two's complement), so
/// a caller that takes the dimension from an untrusted source must range-check
/// it before building the spec.
public func proposalSigningBytes(_ proposal: PairingProposal) -> Data {
    var bytes = Data()
    bytes.reserveCapacity(
        proposal.proposerPublicKey.count + 8 + 4 + proposal.nonce.count
    )
    // 32-byte Ed25519 proposer public key
    bytes.append(contentsOf: proposal.proposerPublicKey)
    // 8-byte LE u64 hyperplane family seed
    var seed = proposal.proposedFamily.seed.littleEndian
    withUnsafeBytes(of: &seed) { bytes.append(contentsOf: $0) }
    // 4-byte LE u32 dimension. `truncatingIfNeeded` keeps the low 32 bits and
    // cannot trap; `UInt32(_:)` would trap on a negative or oversized Int.
    var dim = UInt32(truncatingIfNeeded: proposal.proposedFamily.dimension).littleEndian
    withUnsafeBytes(of: &dim) { bytes.append(contentsOf: $0) }
    // nonce bytes (16 bytes in the standard handshake)
    bytes.append(contentsOf: proposal.nonce)
    return bytes
}
