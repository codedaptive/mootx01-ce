import Testing
import SubstrateTypes
import SubstrateKernel
import SubstrateLib
@testable import LocusKit

/// Pins the sealed flag to adjective bit 27, polarity 1 = sealed, and
/// its independence from trust and neighbouring bits. Seals verify against
/// this bit, so a move would make them verify against the wrong one. Tests
/// the bit contract the `sealed` accessor reads (BitField.extractFlag(adjectiveBitmap, bit: 27)).
@Suite("SealedBitTests", .scratchDirectory)
struct SealedBitTests {

    @Test
    func testBit27SetMeansSealed() {
        let adj = BitField.writeFlag(true, into: 0, bit: 27)
        #expect(BitField.extractFlag(adj, bit: 27))
    }

    @Test
    func testBit27ClearMeansUnsealed() {
        #expect(!BitField.extractFlag(Int64(0), bit: 27))
    }

    /// Sealing must not disturb trust (bits 18-23) — different bits.
    @Test
    func testSealedIndependentOfTrust() {
        let adj = BitField.writeField(3, into: 0, shift: 18, width: 6) // trust 3 in bits 18-23
        #expect(!BitField.extractFlag(adj, bit: 27), "trust set must not set seal")
        let sealed = BitField.writeFlag(true, into: adj, bit: 27)
        #expect(BitField.extractFlag(sealed, bit: 27))
        #expect((sealed >> 18) & 0x3F == 3, "sealing must not disturb trust")
    }

    /// Seal bit (27) must not be read by the neighboring bit-26 accessor.
    @Test
    func testBit27DoesNotCollideWithBit26() {
        let onlySeal = BitField.writeFlag(true, into: 0, bit: 27)
        #expect(!BitField.extractFlag(onlySeal, bit: 26), "27 must not read as 26")
    }
}
