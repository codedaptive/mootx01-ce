// HammingTests.swift
//
// Per-type suite for Hamming (distance + similarity over Fingerprint256).
// Mirrors the Rust `hamming/tests.rs` set, among them: zero_to_zero_is_zero,
// one_bit_difference, maximally_distant, block_restricted_distance,
// self_similarity_is_one.

import Testing
@testable import SubstrateTypes

@Suite("Hamming distance + similarity")
struct HammingTests {

    @Test("distance(zero, zero) is 0")
    func zeroToZeroIsZero() {
        #expect(Hamming.distance(.zero, .zero) == 0)
    }

    @Test("one differing bit is distance 1")
    func oneBitDifference() {
        let b = Fingerprint256(block0: 1, block1: 0, block2: 0, block3: 0)
        #expect(Hamming.distance(.zero, b) == 1)
    }

    @Test("all 256 bits differing is distance 256")
    func maximallyDistant() {
        let b = Fingerprint256(block0: .max, block1: .max, block2: .max, block3: .max)
        #expect(Hamming.distance(.zero, b) == 256)
    }

    @Test("block-restricted distance counts only selected blocks")
    func blockRestrictedDistance() {
        let b = Fingerprint256(block0: .max, block1: 0, block2: 0, block3: 0)
        #expect(Hamming.distance(.zero, b, blocks: .block0) == 64)
        #expect(Hamming.distance(.zero, b, blocks: .block1) == 0)
        #expect(Hamming.distance(.zero, b, blocks: [.block0, .block1]) == 64)
    }

    @Test("self-similarity is 1.0")
    func selfSimilarityIsOne() {
        let fp = Fingerprint256(block0: 0xCAFE, block1: 0xBABE,
                                block2: 0xDEAD, block3: 0xBEEF)
        #expect(Hamming.similarity(fp, fp) == 1.0)
    }

    @Test("similarity of maximally-distant fingerprints is 0.0")
    func maxDistanceSimilarityIsZero() {
        let b = Fingerprint256(block0: .max, block1: .max, block2: .max, block3: .max)
        #expect(Hamming.similarity(.zero, b) == 0.0)
    }

    private var samples: (Fingerprint256, Fingerprint256) {
        (Fingerprint256(block0: 0xCAFE, block1: 0xBABE, block2: 0xDEAD, block3: 0xBEEF),
         Fingerprint256(block0: 0, block1: .max, block2: 0x0F0F0F0F0F0F0F0F, block3: 1))
    }

    @Test("defined block masks preserve distance and exact similarity bits")
    func definedMaskTable() {
        let (a, b) = samples
        let distances = [0, 11, 53, 64, 31, 42, 84, 95, 12, 23, 65, 76, 43, 54, 96, 107]
        let bits: [UInt64] = [
            0x3ff0000000000000, 0x3fea800000000000, 0x3fc6000000000000, 0x3fe0000000000000,
            0x3fe0800000000000, 0x3fe5800000000000, 0x3fd6000000000000, 0x3fe02aaaaaaaaaaa,
            0x3fea000000000000, 0x3fea400000000000, 0x3fdf800000000000, 0x3fe3555555555556,
            0x3fe5400000000000, 0x3fe7000000000000, 0x3fe0000000000000, 0x3fe2a00000000000,
        ]
        for mask in 0..<16 {
            let blocks = BlockMask(rawValue: UInt8(mask))
            #expect(Hamming.distance(a, b, blocks: blocks) == distances[mask])
            #expect(Hamming.similarity(a, b, blocks: blocks).bitPattern == bits[mask])
        }
    }

    @Test("undefined block bits do not inflate similarity", arguments: [
        (UInt8(0x1F), 0.58203125), (0xFF, 0.58203125), (0x13, 0.5), (0x10, 1.0), (0xF0, 1.0),
    ])
    func undefinedMaskSimilarity(mask: UInt8, expected: Double) {
        let (a, b) = samples
        #expect(Hamming.similarity(a, b, blocks: BlockMask(rawValue: mask)).bitPattern == expected.bitPattern)
    }

    @Test("all-ones selector gives zero similarity for opposite fingerprints")
    func undefinedMaskOpposites() {
        let ones = Fingerprint256(block0: .max, block1: .max, block2: .max, block3: .max)
        #expect(Hamming.similarity(.zero, ones, blocks: BlockMask(rawValue: 0xFF)) == 0.0)
    }

    @Test("distance ignores undefined bits for every UInt8 selector")
    func allMaskDistances() {
        let (a, b) = samples
        for mask in UInt8.min...UInt8.max {
            #expect(Hamming.distance(a, b, blocks: BlockMask(rawValue: mask))
                == Hamming.distance(a, b, blocks: BlockMask(rawValue: mask & 0x0F)))
        }
    }

    @Test("similarity ignores undefined bits for every UInt8 selector")
    func allMaskSimilarities() {
        let (a, b) = samples
        for mask in UInt8.min...UInt8.max {
            #expect(Hamming.similarity(a, b, blocks: BlockMask(rawValue: mask)).bitPattern
                == Hamming.similarity(a, b, blocks: BlockMask(rawValue: mask & 0x0F)).bitPattern)
        }
    }

    @Test("HammingDistance alias resolves to Hamming")
    func aliasResolves() {
        let b = Fingerprint256(block0: 0b1011, block1: 0, block2: 0, block3: 0)
        #expect(HammingDistance.distance(.zero, b) == 3)
    }
}
