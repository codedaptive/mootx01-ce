// SimHashInputTests.swift

import Testing
@testable import SubstrateTypes

extension SimHashTests {

    @Test("channelSource lays fields out at the documented bit offsets")
    func block3LayoutRoundtrip() {
        // channel=5 (bits 0–5), sourceType=2 (bits 6–11),
        // sensitivity=32 (bits 18–23).
        let v = SimHashInput.channelSource(channel: 5, sourceType: 2,
                                           captureChannel: 1, sensitivity: 32,
                                           estateUUIDHash: 0xAB,
                                           streamSourceBitset: 0x1234_5678)
        #expect(v[0] & 0x3F == 5)
        #expect((v[0] >> 6) & 0x3F == 2)
        #expect((v[0] >> 18) & 0x3F == 32)
    }
}
