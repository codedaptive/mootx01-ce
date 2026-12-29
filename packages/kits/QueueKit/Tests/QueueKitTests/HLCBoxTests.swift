// HLCBoxTests.swift
//
// Covers HLCBox (HLCBox.swift): the carry into the next millisecond and the
// mapping of an exhausted counter to QueueError.counterExhausted (R-295).
// No filesystem, no clock: `now` is a literal. Names twin the Rust tests (R-14).

import Testing
import SubstrateTypes
@testable import QueueKit

@Suite("HLCBox stamping (R-295)")
struct HLCBoxTests {

    @Test func nextCarriesCounterIntoNextMillisecond() throws {
        let box = HLCBox(HLCGenerator(nodeID: 7,
                                      lastPhysical: 4_102_444_800_000,
                                      lastLogical: Int32.max))
        #expect(try box.next(now: 1_000)
                == HLC(physicalTime: 4_102_444_800_001, logicalCount: 0, nodeID: 7))
    }

    @Test func nextRefusesExhaustedCounterAndKeepsState() {
        let box = HLCBox(HLCGenerator(nodeID: 7,
                                      lastPhysical: Int64.max,
                                      lastLogical: Int32.max))
        for _ in 0..<2 {
            #expect {
                _ = try box.next(now: 1_000)
            } throws: { error in
                guard case QueueError.counterExhausted = error else { return false }
                return true
            }
        }
        #expect(box.generator.currentTime()
                == HLC(physicalTime: Int64.max, logicalCount: Int32.max, nodeID: 7))
    }
}
