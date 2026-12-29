// PairingDimensionBoundsTests.swift
//
// Gate for the pairing wire-width rule: a peer-supplied hyperplane-family
// dimension outside the unsigned 32-bit range is refused when it is decoded,
// as Rust's serde does for its `u32` field, and `proposalSigningBytes` cannot
// trap on any Int.

import Testing
import Foundation
@testable import ConvergenceKitFederation

@Suite("Pairing dimension bounds")
struct PairingDimensionBoundsTests {

    /// Dimensions the wire (a `u32`) cannot carry.
    private static let hostile: [Int64] = [-1, 4_294_967_296, Int64.min, Int64.max]

    /// Dimensions at the edges of the accepted range.
    private static let accepted: [Int64] = [0, 256, 4_294_967_295]

    private func specJSON(dimension: Int64) -> Data {
        Data(#"{"seed":42,"dimension":\#(dimension)}"#.utf8)
    }

    /// A valid proposal encoded by the real encoder, then its dimension
    /// replaced through a JSON parser (no text surgery).
    private func proposalJSON(dimension: Int64) throws -> Data {
        let proposal = PairingProposal(
            proposerPublicKey: Data(repeating: 7, count: 32),
            proposedFamily: HyperplaneFamilySpec(seed: 42, dimension: 256),
            nonce: Data(repeating: 9, count: 16)
        )
        let encoded = try JSONEncoder().encode(proposal)
        var object = try #require(try JSONSerialization.jsonObject(with: encoded) as? [String: Any])
        var family = try #require(object["proposedFamily"] as? [String: Any])
        family["dimension"] = NSNumber(value: dimension)
        object["proposedFamily"] = family
        return try JSONSerialization.data(withJSONObject: object)
    }

    @Test("a spec with a dimension outside 0...UInt32.max is refused at decode",
          arguments: PairingDimensionBoundsTests.hostile)
    func specRefusesHostileDimension(dimension: Int64) {
        #expect(throws: DecodingError.self) {
            _ = try JSONDecoder().decode(HyperplaneFamilySpec.self, from: specJSON(dimension: dimension))
        }
    }

    @Test("a proposal carrying a hostile dimension is refused at decode",
          arguments: PairingDimensionBoundsTests.hostile)
    func proposalRefusesHostileDimension(dimension: Int64) throws {
        let json = try proposalJSON(dimension: dimension)
        #expect(throws: DecodingError.self) {
            _ = try JSONDecoder().decode(PairingProposal.self, from: json)
        }
    }

    @Test("an acceptance carrying a hostile dimension is refused at decode",
          arguments: PairingDimensionBoundsTests.hostile)
    func acceptanceRefusesHostileDimension(dimension: Int64) throws {
        let object: [String: Any] = [
            "accepterPublicKey": Data(repeating: 1, count: 32).base64EncodedString(),
            "acceptedFamily": ["seed": 42, "dimension": NSNumber(value: dimension)],
            "signatureOfProposal": Data(repeating: 2, count: 64).base64EncodedString(),
        ]
        let json = try JSONSerialization.data(withJSONObject: object)
        #expect(throws: DecodingError.self) {
            _ = try JSONDecoder().decode(PairingAcceptance.self, from: json)
        }
    }

    @Test("the edges of the accepted range decode",
          arguments: PairingDimensionBoundsTests.accepted)
    func specAcceptsRangeEdges(dimension: Int64) throws {
        let spec = try JSONDecoder().decode(HyperplaneFamilySpec.self, from: specJSON(dimension: dimension))
        #expect(Int64(spec.dimension) == dimension)
    }

    // Swift-only: Rust's `dimension` is a `u32`, so no Rust value can hold the
    // out-of-range input this test hands to the signing function.
    @Test("proposalSigningBytes does not trap on a directly constructed out-of-range dimension")
    func signingBytesNeverTraps() {
        for dimension in Self.hostile {
            let proposal = PairingProposal(
                proposerPublicKey: Data(repeating: 7, count: 32),
                proposedFamily: HyperplaneFamilySpec(seed: 42, dimension: Int(dimension)),
                nonce: Data(repeating: 9, count: 16)
            )
            #expect(proposalSigningBytes(proposal).count == 32 + 8 + 4 + 16)
        }
    }

    @Test("in-range dimensions keep their little-endian u32 wire bytes")
    func signingBytesInRangeLayout() {
        let proposal = PairingProposal(
            proposerPublicKey: Data(repeating: 7, count: 32),
            proposedFamily: HyperplaneFamilySpec(seed: 42, dimension: 4_294_967_295),
            nonce: Data(repeating: 9, count: 16)
        )
        let bytes = proposalSigningBytes(proposal)
        #expect(Array(bytes[40..<44]) == [0xFF, 0xFF, 0xFF, 0xFF])
    }
}
