// QueryProofGroundingTokenTests+KGFactBitmapDecode.swift
// How KGFact decodes absent bitmap keys and reserved assertion raws from the wire form.
import Foundation
import Testing
@testable import LocusKit

extension QueryProofGroundingTokenTests {
    /// Absent bitmap keys decode as 0, and reserved assertion raws (4-7) read as
    /// asserted. The Rust receiver reads both the same way.
    @Test func absentBitmapsAndReservedAssertionRawsReadAsSwiftDefines() throws {
        let base: [String: Any] = ["id": "f", "subject": "Ada", "predicate": "likes", "object": "tea",
                                   "sourceDrawerID": "d", "filedAt": 0]
        let bare = try JSONDecoder().decode(KGFact.self, from: JSONSerialization.data(withJSONObject: base))
        #expect(bare.adjectiveBitmap == 0 && bare.operationalBitmap == 0 && bare.provenanceBitmap == 0)
        #expect(bare.assertionKind == .asserted)
        for raw in 4...7 {
            var reserved = base; reserved["operationalBitmap"] = raw << 4
            let fact = try JSONDecoder().decode(KGFact.self, from: JSONSerialization.data(withJSONObject: reserved))
            #expect(fact.assertionKind == .asserted, "raw \(raw)")
        }
        var contradicted = base; contradicted["operationalBitmap"] = 3 << 4
        #expect(try JSONDecoder().decode(KGFact.self, from: JSONSerialization.data(withJSONObject: contradicted)).assertionKind == .contradicted)
    }
}
