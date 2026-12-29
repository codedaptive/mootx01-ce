// HyperplaneFamilyTests.swift
//
// Per-type suite for HyperplaneFamily + Hyperplane decoding. Rust-twinned tests
// use camelCase names matching their snake_case counterparts in the Rust
// `hyperplane/tests.rs` module, including the family wire-shape test.

import Foundation
import Testing
@testable import SubstrateTypes

@Suite("HyperplaneFamily + Hyperplane")
struct HyperplaneFamilyTests {

    /// Twin of `hyperplane_family_wire_shape` in the Rust hyperplane/tests.rs.
    @Test func hyperplaneFamilyWireShape() throws {
        let family = HyperplaneFamily.blockFamilies(baseSeed: [UInt8](repeating: 0x42, count: 32))[1]
        let json = try JSONEncoder().encode(family)
        let wire = try #require(try JSONSerialization.jsonObject(with: json) as? [String: Any])
        #expect(Set(wire.keys) == Set(["blockIndex", "inputBitLength", "planes"]))
        #expect(wire["blockIndex"] as? Int == 1)
        #expect(wire["inputBitLength"] as? Int == 64)
        let planes = try #require(wire["planes"] as? [Any])
        #expect(planes.count == 64)
        #expect(try JSONDecoder().decode(HyperplaneFamily.self, from: json) == family)
    }

    private func plane(bitLength: Int = 64) -> [String: Any] {
        ["positiveMask": [5], "negativeMask": [2], "bitLength": bitLength]
    }

    private func family(blockIndex: Int = 1, inputBitLength: Int = 64,
                        planes: [[String: Any]]) -> [String: Any] {
        ["blockIndex": blockIndex, "inputBitLength": inputBitLength, "planes": planes]
    }

    private func refuses<T: Decodable>(_ type: T.Type, json: Data, message: String) -> Bool {
        do {
            _ = try JSONDecoder().decode(type, from: json)
            return false
        } catch {
            guard case DecodingError.dataCorrupted(let context) = error else { return false }
            return context.debugDescription.contains(message)
        }
    }

    /// Twin of `hyperplane_decode_refuses_unequal_mask_lengths` in the Rust hyperplane/tests.rs.
    @Test func hyperplaneDecodeRefusesUnequalMaskLengths() throws {
        let json = try JSONSerialization.data(withJSONObject: [
            "positiveMask": [5], "negativeMask": [2, 0], "bitLength": 64,
        ])
        #expect(refuses(Hyperplane.self, json: json,
                        message: "positiveMask and negativeMask must have equal length"))
    }

    /// Twin of `hyperplane_decode_refuses_masks_shorter_than_bit_length` in the Rust hyperplane/tests.rs.
    @Test func hyperplaneDecodeRefusesMasksShorterThanBitLength() throws {
        let json = try JSONSerialization.data(withJSONObject: plane(bitLength: 65))
        #expect(refuses(Hyperplane.self, json: json, message: "masks must cover bitLength"))
    }

    /// Twin of `hyperplane_decode_accepts_masks_covering_bit_length_exactly` in the Rust hyperplane/tests.rs.
    @Test func hyperplaneDecodeAcceptsMasksCoveringBitLengthExactly() throws {
        let json = try JSONSerialization.data(withJSONObject: plane())
        let decoded = try JSONDecoder().decode(Hyperplane.self, from: json)
        #expect(decoded == Hyperplane(positiveMask: [5], negativeMask: [2], bitLength: 64))
    }

    /// Twin of `hyperplane_decode_refuses_negative_bit_length` in the Rust hyperplane/tests.rs.
    @Test func hyperplaneDecodeRefusesNegativeBitLength() throws {
        let json = try JSONSerialization.data(withJSONObject: plane(bitLength: -1))
        #expect(refuses(Hyperplane.self, json: json, message: "bitLength must not be negative"))
    }

    /// Twin of `hyperplane_family_decode_refuses_block_index_out_of_range` in the Rust hyperplane/tests.rs.
    @Test func hyperplaneFamilyDecodeRefusesBlockIndexOutOfRange() throws {
        for blockIndex in [4, -1] {
            let json = try JSONSerialization.data(withJSONObject: family(
                blockIndex: blockIndex, planes: Array(repeating: plane(), count: 64)))
            #expect(refuses(HyperplaneFamily.self, json: json, message: "blockIndex must be 0...3"))
        }
    }

    /// Twin of `hyperplane_family_decode_refuses_wrong_plane_count` in the Rust hyperplane/tests.rs.
    @Test func hyperplaneFamilyDecodeRefusesWrongPlaneCount() throws {
        for count in [63, 65] {
            let json = try JSONSerialization.data(withJSONObject: family(
                planes: Array(repeating: plane(), count: count)))
            #expect(refuses(HyperplaneFamily.self, json: json, message: "family requires exactly 64 planes"))
        }
    }

    /// Twin of `hyperplane_family_decode_refuses_plane_width_mismatch` in the Rust hyperplane/tests.rs.
    @Test func hyperplaneFamilyDecodeRefusesPlaneWidthMismatch() throws {
        var planes = Array(repeating: plane(), count: 64)
        planes[31] = plane(bitLength: 63)
        let json = try JSONSerialization.data(withJSONObject: family(planes: planes))
        #expect(refuses(HyperplaneFamily.self, json: json,
                        message: "every plane's bitLength must equal inputBitLength"))
    }

    /// Twin of `hyperplane_family_decode_refuses_negative_input_bit_length` in the Rust hyperplane/tests.rs.
    @Test func hyperplaneFamilyDecodeRefusesNegativeInputBitLength() throws {
        let json = try JSONSerialization.data(withJSONObject: family(
            inputBitLength: -1, planes: Array(repeating: plane(), count: 64)))
        #expect(refuses(HyperplaneFamily.self, json: json, message: "inputBitLength must not be negative"))
    }
}
