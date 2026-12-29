// Tests encoder-to-anchor mapping and the anchor's JSON keys.

import Foundation
import Testing
@testable import EideticLib

@Suite("AnchorMapping")
struct AnchorMappingTests {
    @Test func lookupCarriesMediumConfidenceForResolvedCode() {
        // Checks the mapping every lookup uses: resolved codes carry medium confidence (32), independently of the encoder's code selection.
        let anchor = EideticLib.anchorFromEncoded((code: "570", conceptQID: "Q420"), dataVersion: "fixture")
        #expect(anchor.confidence == 32)
    }

    @Test func anchorFromEncodedPassesCodeAndQIDThrough() {
        let cases: [(code: String?, qid: String?, expectedCode: String, expectedQID: String?, confidence: UInt8)] = [
            ("540", "Q2329", "540", "Q2329", 32),
            ("540", nil, "540", nil, 32),
            ("000", nil, "000", nil, 32),
            (nil, "Q2329", "", nil, 0),
        ]
        for item in cases {
            let anchor = EideticLib.anchorFromEncoded((code: item.code, conceptQID: item.qid), dataVersion: "fixture-1.2.3")
            #expect(anchor.code == item.expectedCode)
            #expect(anchor.wikidataQID == item.expectedQID)
            #expect(anchor.confidence == item.confidence)
            #expect(anchor.dataVersion == "fixture-1.2.3")
        }
    }

    @Test func anchorJsonKeyMatchesSwiftCodable() throws {
        let anchor = Anchor(code: "547", wikidataQID: "Q11165", confidence: 32, dataVersion: "0.1.0")
        let data = try JSONEncoder().encode(anchor)
        let object = try #require(JSONSerialization.jsonObject(with: data) as? [String: Any])
        #expect(Set(object.keys) == Set(["code", "wikidataQID", "confidence", "dataVersion"]))
    }
}
