// PairingHandshake.swift
//
// Pairing handshake per cookbook § 12.2 and paper § 9.2.
//
// Establishes a trust relationship between two estates and
// constructs a shared hyperplane family under which their
// fingerprints become comparable. Five-step protocol:
//
//   1. Out-of-band agreement: 32-byte pairing nonce exchanged
//      via QR code, manual code, or OS-mediated key exchange.
//   2. Hyperplane family generation: each estate independently
//      generates the shared family using SplitMix64 seeded by
//      the nonce mixed with the lower estate UUID. The
//      determinism guarantees both estates produce the same
//      family without further coordination.
//   3. Family key: H_shared_<case>_<peer_uuid_short> names the
//      shared hyperplane family. PairingRecord carries the key;
//      storing the family is the caller's responsibility.
//   4. Initial sync: each estate exchanges its scope-shareable
//      audit log with the other, applying G-Set union.
//   5. Handshake audit event: each estate appends an audit
//      event with actor pairing_handshake, mutation kind pair.
//
// Dissolution reverses step 4 (no further sync), retains the
// family (so asOf queries can recompute under it), and emits a
// pairing_handshake unpair audit event.
//
// Used by:
//   § 12.2 cookbook  Pairing handshake definition (this file)
//   § 9.2 paper      Five-step handshake recapitulated
//   § 9.5 paper      Dissolution semantics
//   § 16.1 cookbook  paired_estates manifest key block

import Foundation
import SubstrateTypes

public enum PairingHandshake {

    /// Generate the shared four-block hyperplane family set
    /// deterministically from the pairing nonce. Cookbook section
    /// 12.2: both estates derive identical families from the same
    /// nonce and estate-UUID pair, so federation reductions across
    /// the pair are bit-comparable. The families are built through
    /// the same canonical routine as the estate-local families, so
    /// the shared and local constructions cannot drift: per-block
    /// diversified seeds and the canonical widths [192, 64, 64, 64].
    public static func generateSharedFamily(nonce: PairingNonce,
                                            estateA: UUID,
                                            estateB: UUID,
                                            density: Double = 1.0) -> [HyperplaneFamily] {
        let base = HyperplaneFamily.expandSeed64(
            nonce.seedWith(estateA: estateA, estateB: estateB))
        return HyperplaneFamily.blockFamilies(baseSeed: base, density: density)
    }

    /// Compute the canonical key naming a shared hyperplane family.
    /// Format: H_shared_<case>_<peer_uuid_short>.
    /// PairingRecord carries the key; storing the family is the caller's responsibility.
    public static func sharedFamilyKey(case federationCase: FederationCase,
                                       peerEstate: UUID) -> String {
        let caseName: String
        switch federationCase {
        case .household: caseName = "household"
        case .fleet:     caseName = "fleet"
        case .industry:  caseName = "industry"
        }
        let peerShort = peerEstate.uuidString.prefix(8).lowercased()
        return "H_shared_\(caseName)_\(peerShort)"
    }

    public static func buildPairEvent(peerEstate: UUID,
                                      federationCase: FederationCase,
                                      families: [HyperplaneFamily],
                                      hlc: HLC) -> PairingAuditPayload {
        return PairingAuditPayload(mutationKind: "pair",
                                   peerEstate: peerEstate,
                                   federationCase: federationCase,
                                   sharedFamilyHash: combinedFamilyHash(families),
                                   hlc: hlc)
    }

    public static func buildUnpairEvent(peerEstate: UUID,
                                        federationCase: FederationCase,
                                        families: [HyperplaneFamily],
                                        hlc: HLC) -> PairingAuditPayload {
        return PairingAuditPayload(mutationKind: "unpair",
                                   peerEstate: peerEstate,
                                   federationCase: federationCase,
                                   sharedFamilyHash: combinedFamilyHash(families),
                                   hlc: hlc)
    }

    /// FNV-1a-mix the per-family `canonicalHash()` outputs in
    /// block_index order.
    private static func combinedFamilyHash(_ families: [HyperplaneFamily]) -> UInt64 {
        var h: UInt64 = 0xCBF29CE484222325
        for f in families {
            let part = f.canonicalHash()
            for shift in stride(from: 56, through: 0, by: -8) {
                h ^= UInt64((part >> shift) & 0xFF)
                h = h &* 0x100000001B3
            }
        }
        return h
    }
}
