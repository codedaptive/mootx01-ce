// EngramLibTests+Fixtures.swift
//
// Shared fixtures for the suite's test files: the chest placement key
// vectors shared with the Rust port, read by ChestPlacementTests and
// MortonKeyTests.

import SubstrateTypes

extension EngramLibTests {

    static let vecFingerprint = Fingerprint256(block0: 0x0123456789ABCDEF, block1: 0xFEDCBA9876543210,
                                               block2: 0x0F0F0F0F0F0F0F0F, block3: 0xAAAAAAAAAAAAAAAA)
    static let vecKey: [UInt64] = [0x0153494B6173682F, 0xC097888FA0B6F9BE, 0xFBACB3B49B8D9791, 0x3F2937711F490711,
                                   0x15BB05FB15FA01FE, 0x11FE01BE11BE10FE, 0x88DC989C889C99D8, 0x89D8D9D8C9D989C9]
}
