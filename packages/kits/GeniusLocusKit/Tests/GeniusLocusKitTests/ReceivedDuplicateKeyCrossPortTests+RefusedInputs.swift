// ReceivedDuplicateKeyCrossPortTests+RefusedInputs.swift
// ReceivedDuplicateKeyCrossPortTests: refused cases, bare-decode merges, non-UTF-8 text and deep nesting (suite declared in ReceivedDuplicateKeyCrossPortTests.swift).

import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

extension ReceivedDuplicateKeyCrossPortTests {
    @Test("every refused case is refused by the entry point and the receiver's read, and read by a bare decode")
    func theRefusedCasesAreRefused() throws {
        let f = try Fixture.load()
        #expect(f.refused.count == 40)
        #expect(Set(f.refused.map(\.rule)) == ["duplicate", "dictionaryKey", "text", "confusableKey", "integer", "escape",
                                               "identifier", "kind"])
        for c in f.refused {
            let bytes = Data(c.text.utf8)
            if Self.refusedByJSONDecoder.contains(c.name) {
                // `JSONDecoder` refuses it, and Rust's fact read takes it as
                // no integer (stored as 0), so the check refuses it in both
                // ports.
                #expect(throws: (any Error).self, "\(c.name)") { try Self.bareDecode(c) }
            } else {
                // `JSONDecoder` alone reads the case, so the refusal comes
                // from the entry point's rules and from nothing else.
                #expect(throws: Never.self, "\(c.name)") { try Self.bareDecode(c) }
            }
            #expect(throws: DecodingError.self, "\(c.name)") { try ReceivedJSON.check(bytes, as: Self.document(c.artifactID)) }
            #expect(throws: (any Error).self, "\(c.name)") { try Self.receive(c) }
        }
    }

    /// The divergence rule 2 closes: `[String: _]` merges two keys that are
    /// equal under normalization (Swift `String ==`), where Rust's map keeps
    /// both. Measured on the bare decode of each `dictionaryKey` case.
    @Test("a bare decode merges the equivalent dictionary keys and keeps a non-equivalent pair")
    func aBareDecodeMergesEquivalentKeys() throws {
        let f = try Fixture.load()
        let cases = Dictionary(uniqueKeysWithValues: f.refused.filter { $0.rule == "dictionaryKey" }.map { ($0.name, Data($0.text.utf8)) })
        #expect(cases.count == 5)
        let canonical = try JSONDecoder().decode(ReceivedCanonicalFacts.self, from: try #require(cases["canonicalValuesNormalization"]))
        #expect(canonical.canonicalValues.count == 1)
        let kelvin = try JSONDecoder().decode(ReceivedCanonicalFacts.self, from: try #require(cases["templateFieldsKelvin"]))
        #expect(kelvin.canonicalValues.first?.value.templatePayload?.fields.count == 1)
        // Non-ASCII but not equivalent to the ASCII key: two keys in both
        // ports' bare decode, refused by position alone.
        let envelope = try JSONDecoder().decode(DerivationResult.self, from: try #require(cases["coveredRangesByShapeNonASCII"]))
        #expect(envelope.coverage.coveredRangesByShape.count == 2)
    }

    /// UTF-16 and UTF-32 JSON, which `JSONDecoder` reads and serde_json
    /// refuses, are refused by the control-byte rule; so is a raw control byte
    /// inside a string. Not in the shared fixture, whose texts are UTF-8.
    @Test("UTF-16 and UTF-32 text and a raw control byte are refused")
    func nonUTF8TextIsRefused() throws {
        let f = try Fixture.load()
        for encoding: String.Encoding in [.utf16LittleEndian, .utf16BigEndian, .utf32LittleEndian, .utf32BigEndian] {
            let bytes = try #require(f.baseArtifact.data(using: encoding))
            #expect(try JSONDecoder().decode([KGFact].self, from: bytes).count == 1, "\(encoding)")
            #expect(throws: DecodingError.self, "\(encoding)") { try ReceivedJSON.check(bytes, as: .facts) }
            #expect(throws: DecodingError.self, "\(encoding)") { try GeniusLocusKit.receivedFacts(["facts-v1": bytes]) }
        }
        let control = Data(f.baseArtifact.replacingOccurrences(of: "Ada lives in Paris", with: "Ada lives\u{01}in Paris").utf8)
        #expect(throws: DecodingError.self) { try ReceivedJSON.check(control, as: .facts) }
    }

    /// Nesting past `FactJSONKeys.maximumNesting` (64) is refused before any
    /// per-container work; `JSONDecoder` reads it. The scan holds no path per
    /// container, so a megabyte of `[` is refused at once instead of costing
    /// the square of its depth.
    @Test("nesting deeper than 64 is refused, 64 is not")
    func deepNestingIsRefused() throws {
        func nested(_ depth: Int) -> Data { Data((String(repeating: "[", count: depth) + String(repeating: "]", count: depth)).utf8) }
        try ReceivedJSON.check(nested(64), as: .facts)
        #expect(throws: DecodingError.self) { try ReceivedJSON.check(nested(65), as: .facts) }
        #expect((try? JSONSerialization.jsonObject(with: nested(100))) != nil)
        #expect(throws: DecodingError.self) { try ReceivedJSON.check(nested(100), as: .facts) }
        // A megabyte of `[` is refused by the depth guard, at the 65th open
        // bracket and before the duplicate-key pass: the reason names that guard.
        // The cost is bounded by this thread's CPU time, not the wall clock: a
        // linear pass over a megabyte costs milliseconds, the per-container path
        // copy this guards against would cost the square of the depth, and time
        // spent waiting for a core on a loaded machine does not count.
        var reason: String?
        let cpuBefore = Self.threadCPUTime()
        do {
            try ReceivedJSON.check(Data(repeating: UInt8(ascii: "["), count: 1 << 20), as: .envelope)
        } catch DecodingError.dataCorrupted(let context) {
            reason = context.debugDescription
        }
        let cpuSpent = Self.threadCPUTime() - cpuBefore
        #expect(reason == "received JSON nests deeper than 64 levels")
        #expect(cpuSpent < .seconds(1), "refusing a megabyte of [ used \(cpuSpent) of CPU")
    }
}
