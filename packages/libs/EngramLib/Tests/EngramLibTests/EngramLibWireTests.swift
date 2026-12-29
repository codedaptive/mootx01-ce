// EngramLibWireTests.swift
//
// swift-testing suite for Engram's wire form and block accessors: the
// 32-byte wireBytes round trip, the wrong-length error, block0..block3 and
// Engram.zero. It deliberately imports only EngramLib (no SubstrateTypes,
// no @testable) so it proves these members are reachable through the alias
// from an EngramLib-only import under Swift's default member visibility
// (MemberImportVisibility, SE-0444, is not enabled).
// Twin of the Rust tests wire_round_trip, wire_wrong_length, wire_blocks
// and wire_zero. Expected bytes are hand-written little-endian literals.

import Testing
import EngramLib

@Suite("EngramLib wire")
struct EngramLibWireTests {

    static let sample = Engram(
        blocks: 0x0123_4567_89AB_CDEF, 0xFEDC_BA98_7654_3210,
        0x0F0F_0F0F_0F0F_0F0F, 0xAAAA_AAAA_AAAA_AAAA)

    static let sampleWire: [UInt8] = [
        0xEF, 0xCD, 0xAB, 0x89, 0x67, 0x45, 0x23, 0x01,
        0x10, 0x32, 0x54, 0x76, 0x98, 0xBA, 0xDC, 0xFE,
        0x0F, 0x0F, 0x0F, 0x0F, 0x0F, 0x0F, 0x0F, 0x0F,
        0xAA, 0xAA, 0xAA, 0xAA, 0xAA, 0xAA, 0xAA, 0xAA,
    ]

    @Test func wireRoundTrip() throws {
        #expect(Self.sample.wireBytes == Self.sampleWire)
        #expect(try Engram(wireBytes: Self.sampleWire) == Self.sample)
    }

    @Test(arguments: [31, 33])
    func wireWrongLength(n: Int) {
        do {
            _ = try Engram(wireBytes: [UInt8](repeating: 0, count: n))
            Issue.record("expected invalidWireLength(\(n)), no error thrown")
        } catch EngramLib.WireError.invalidWireLength(let got) {
            #expect(got == n)
        } catch {
            Issue.record("expected invalidWireLength(\(n)), got \(error)")
        }
    }

    @Test func wireBlocks() {
        #expect(Self.sample.block0 == 0x0123_4567_89AB_CDEF)
        #expect(Self.sample.block1 == 0xFEDC_BA98_7654_3210)
        #expect(Self.sample.block2 == 0x0F0F_0F0F_0F0F_0F0F)
        #expect(Self.sample.block3 == 0xAAAA_AAAA_AAAA_AAAA)
    }

    @Test func wireZero() {
        #expect(Engram.zero.wireBytes == [UInt8](repeating: 0, count: 32))
        #expect(Engram.zero.block0 == 0)
        #expect(Engram.zero.block1 == 0)
        #expect(Engram.zero.block2 == 0)
        #expect(Engram.zero.block3 == 0)
    }
}
