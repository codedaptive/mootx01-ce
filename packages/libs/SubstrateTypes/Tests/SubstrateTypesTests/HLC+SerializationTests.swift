// HLC+SerializationTests.swift

import Foundation
import Testing
@testable import SubstrateTypes

extension HLCTests {

    @Test("wireBytes round-trips through init(wireBytes:)")
    func wireRoundTrip() throws {
        let t = HLC(physicalTime: 0x1234_5678_9ABC, logicalCount: 42, nodeID: 7)
        let wire = t.wireBytes
        let back = try HLC(wireBytes: wire)
        #expect(t == back)
    }

    @Test("init(wireBytes:) rejects a wrong-length buffer")
    func wireBytesWrongLengthThrows() {
        #expect(throws: HLCError.invalidWireLength(15)) {
            _ = try HLC(wireBytes: [UInt8](repeating: 0, count: 15))
        }
    }
}
