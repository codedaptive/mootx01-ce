// AnchorTests.swift

import Testing
import Foundation
import EideticLib

extension EideticLibTests {

    @Test("anchor round-trips through JSON")
    func anchorRoundTripsThroughJSON() throws {
        let anchor = Anchor(
            code: "503",
            wikidataQID: "Q2329",
            confidence: 48,
            dataVersion: "1.0.0"
        )
        let data = try JSONEncoder().encode(anchor)
        let decoded = try JSONDecoder().decode(Anchor.self, from: data)
        #expect(decoded == anchor)
    }
}
