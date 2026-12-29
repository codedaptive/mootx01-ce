// FNVTests.swift
//
// FNV string-hash and byte-consumer pins shared with Rust's fnv.rs and
// hyperplane/tests.rs tests: all three hash widths, lattice-anchor hashing,
// diversified seeds, and canonical family hashing. Also covers offset
// bases, determinism, low-16 truncation, and independent hash families.

import Testing
@testable import SubstrateTypes

@Suite("FNV-1a hash family")
struct FNVTests {

    @Test("contract vectors pin all hash widths and lattice anchor hashing")
    func contractVectors() {
        let cases: [(String, UInt64, UInt32, UInt16)] = [
            ("", 0xcbf29ce484222325, 0x811c9dc5, 0x2325),
            ("a", 0xaf63dc4c8601ec8c, 0xe40c292c, 0xec8c),
            ("613.71", 0xed1ac2c5b693fcfd, 0x495699dd, 0xfcfd),
            ("foobar", 0x85944171f73967e8, 0xbf9cf968, 0x67e8),
        ]
        for (input, expected64, expected32, expected16) in cases {
            #expect(FNV.hash64(input) == expected64)
            #expect(FNV.hash32(input) == expected32)
            #expect(FNV.hash16(input) == expected16)
            #expect(LatticeAnchor.fnv1a64(input) == expected64)
        }
    }

    @Test("diversified seeds for blocks 0 through 3 retain their bytes")
    func diversifiedSeedVectors() {
        let base = (0..<32).map { UInt8($0) }
        let expected: [[UInt8]] = [
            [0x8b, 0xe5, 0x41, 0x09, 0xe6, 0xc7, 0xdf, 0x96,
             0x65, 0x4d, 0xab, 0x72, 0x08, 0xde, 0x44, 0x1a,
             0xa6, 0xd2, 0xad, 0x1f, 0x20, 0xe8, 0xb9, 0xd8,
             0x39, 0xb5, 0xd0, 0xdf, 0x66, 0x27, 0x59, 0xfc],
            [0xf4, 0xf8, 0x04, 0x92, 0x7b, 0xf0, 0x5e, 0xce,
             0x1a, 0xe9, 0xbb, 0x03, 0xb2, 0x89, 0x21, 0x65,
             0xba, 0x11, 0x45, 0xb1, 0x32, 0x54, 0xfa, 0xc5,
             0xe0, 0x70, 0x86, 0x10, 0xfd, 0xd6, 0x0d, 0x79],
            [0xcb, 0xb8, 0x54, 0xf3, 0xb0, 0x8d, 0x8d, 0x17,
             0x32, 0x6b, 0x90, 0x8d, 0xbb, 0xc1, 0x09, 0xd2,
             0x56, 0xa2, 0x57, 0x72, 0xf3, 0x19, 0x8c, 0xf4,
             0x0c, 0xcd, 0xae, 0x15, 0x86, 0x27, 0xf6, 0xe7],
            [0x42, 0x4f, 0x90, 0x87, 0x4f, 0xe4, 0x67, 0xab,
             0x8f, 0xd9, 0x2f, 0xeb, 0x80, 0x7a, 0x06, 0x6b,
             0x69, 0x27, 0x75, 0x50, 0x52, 0x4d, 0xee, 0x08,
             0xdd, 0xab, 0xdc, 0x0a, 0x49, 0x51, 0xf8, 0xad],
        ]
        for block in 0..<4 {
            #expect(HyperplaneFamily.diversifiedSeed(base: base, blockIndex: block) == expected[block])
        }
    }

    @Test("canonical family hash retains the big-endian wire pin")
    func canonicalHashVector() {
        let planes = (0..<64).map {
            Hyperplane(positiveMask: [UInt64($0)], negativeMask: [0], bitLength: 64)
        }
        let family = HyperplaneFamily(blockIndex: 1, inputBitLength: 64, planes: planes)
        #expect(family.canonicalHash() == 0x117f1aa22ddf722c)
    }

    @Test("hash64 is deterministic and input-sensitive")
    func hash64IsDeterministic() {
        #expect(FNV.hash64("hello") == FNV.hash64("hello"))
        #expect(FNV.hash64("hello") != FNV.hash64("world"))
    }

    @Test("hash32 is deterministic and input-sensitive")
    func hash32IsDeterministic() {
        #expect(FNV.hash32("hello") == FNV.hash32("hello"))
        #expect(FNV.hash32("hello") != FNV.hash32("world"))
    }

    @Test("hash16 is the low-16 truncation of hash64")
    func hash16IsLowTruncationOfHash64() {
        let s = "drawer-fingerprint-test"
        #expect(FNV.hash16(s) == UInt16(truncatingIfNeeded: FNV.hash64(s)))
    }

    @Test("hash64 and hash32 are independent families")
    func hash64AndHash32AreIndependentFamilies() {
        // Different offset bases and primes produce distinct results for this input.
        let s = "GeniusLocus"
        #expect(UInt32(truncatingIfNeeded: FNV.hash64(s)) != FNV.hash32(s))
    }
}
