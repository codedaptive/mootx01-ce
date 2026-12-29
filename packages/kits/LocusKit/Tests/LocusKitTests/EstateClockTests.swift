import Foundation
import PersistenceKit
import SubstrateTypes
import Testing
@testable import LocusKit

/// The registry is process-wide, so every test that reaches it uses estate
/// texts no other test uses.
struct EstateClockTests {
    @Test(arguments: [
        ("a", Int32(0x640C_292C)),
        ("estate-clock-tests-one", Int32(0x004D_AFAB)),
        ("6F1C2B3A-0D4E-4F5A-9B8C-7D6E5F4A3B2C", Int32(0x1F03_9D22)),
    ])
    func nodeID(text: String, expected: Int32) {
        #expect(EstateClock.nodeID(estateText: text) == expected)
    }

    @Test func shared() throws {
        let text = "estate-clock-tests-one"
        let clock = EstateClock.shared(estateText: text)
        #expect(EstateClock.shared(estateText: text) === clock)
        #expect(EstateClock.shared(estateText: UUID().uuidString) !== clock)
        #expect(try clock.stamp(now: 1_000) == HLC(physicalTime: 1_000, logicalCount: 0, nodeID: 0x004D_AFAB),
                "made at the estate's node, state zero")
    }

    /// Rows: an optional draw before the install, the injected generator, and
    /// the next stamp. An older injected state never moves the clock back.
    @Test(arguments: [
        (Int64?.none, HLCGenerator(nodeID: 42, lastPhysical: 9_000, lastLogical: 4),
         HLC(physicalTime: 9_000, logicalCount: 5, nodeID: 42)),
        (Int64?.some(20_000), HLCGenerator(nodeID: 42, lastPhysical: 9_000, lastLogical: 4),
         HLC(physicalTime: 20_000, logicalCount: 1, nodeID: 42)),
    ])
    func install(drawFirst: Int64?, injected: HLCGenerator, expected: HLC) throws {
        let text = UUID().uuidString
        let earlier = EstateClock.shared(estateText: text)
        let drawn = try drawFirst.map { try earlier.stamp(now: $0) }
        let installed = EstateClock.install(estateText: text, generator: injected)
        #expect(installed === earlier)
        let next = try earlier.stamp(now: 1)
        #expect(next == expected)
        if let drawn { #expect(drawn < next, "the next stamp sorts after every earlier draw") }
    }

    @Test(arguments: [
        (HLCGenerator(nodeID: 7), Int64(1_000), HLC(physicalTime: 1_000, logicalCount: 0, nodeID: 7)),
        (HLCGenerator(nodeID: 7, lastPhysical: 5_000, lastLogical: 2), Int64(1),
         HLC(physicalTime: 5_000, logicalCount: 3, nodeID: 7)),
    ])
    func stamp(generator: HLCGenerator, now: Int64, expected: HLC) throws {
        #expect(try EstateClock(generator: generator).stamp(now: now) == expected)
    }

    @Test func exhaustedClockStaysExhaustedAfterALowerInstall() throws {
        let clock = EstateClock(generator: HLCGenerator(nodeID: 1, lastPhysical: .max, lastLogical: .max))
        #expect(throws: LocusKitError.hlcCounterExhausted) { try clock.stamp(now: 0) }
        #expect(throws: LocusKitError.hlcCounterExhausted, "the refusal left the state as it was") {
            try clock.stamp(now: .max)
        }
        clock.adopt(HLCGenerator(nodeID: 3, lastPhysical: 5_000, lastLogical: 2))
        #expect(throws: LocusKitError.hlcCounterExhausted, "a lower state never moves the clock back") {
            try clock.stamp(now: 1)
        }
    }

    @Test func estateStamp() {
        let text = UUID().uuidString
        _ = EstateClock.install(estateText: text,
            generator: HLCGenerator(nodeID: 1, lastPhysical: .max, lastLogical: .max))
        #expect(throws: StorageError.constraintViolation(
            detail: "R-295: the HLC counter is exhausted: the write is refused with nothing written")) {
            try EstateClock.estateStamp(estateText: text, now: Date(timeIntervalSince1970: 1))
        }
    }
}
