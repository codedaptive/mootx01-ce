// ReceivedDuplicateKeyCrossPortTests+AcceptedInputs.swift
// ReceivedDuplicateKeyCrossPortTests: accepted controls, bare-decode reads, confusable scalars and positions (suite declared in ReceivedDuplicateKeyCrossPortTests.swift).

import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

extension ReceivedDuplicateKeyCrossPortTests {
    @Test("the controls are accepted: no duplicate, normalization in a fact object, ASCII dictionary keys, 19 digits")
    func theControlsAreAccepted() throws {
        let f = try Fixture.load()
        #expect(f.accepted.count == 13)
        for c in f.accepted {
            try ReceivedJSON.check(Data(c.text.utf8), as: Self.document(c.artifactID))
            #expect(try Self.receive(c) == 1, "\(c.name)")
        }
        let wide = try #require(f.accepted.first { $0.name == "int64Bitmap19Digits" })
        #expect(try GeniusLocusKit.receivedFacts(["facts-v1": Data(wide.text.utf8)]).facts.first?.templateBitmap == 1 << 62)
        // The normalization controls name two keys Swift's `String ==` calls equal.
        #expect("\u{00E9}" == "e\u{0301}")
    }

    /// What the 2S21f rules close, measured on the bare `JSONDecoder` decode
    /// (no product line reverted). It reads the Kelvin-sign `workKey`, written
    /// first, as `workKey` (Rust's typed decode ignores it and reads the ASCII
    /// one, `fact-extraction`). It reads `1.0` and `1e2` into integer fields
    /// (serde refuses the typed one; Rust's fact read takes them as no
    /// integer). And `String ==` calls a Kelvin-sign id equal to an ASCII `K`
    /// id, where Rust compares bytes.
    @Test("a bare decode reads the Kelvin-sign key, fractional integers and equivalent ids")
    func aBareDecodeReadsWhatTheCheckRefuses() throws {
        let f = try Fixture.load()
        func bytes(_ name: String) throws -> Data { Data(try #require(f.refused.first { $0.name == name }).text.utf8) }
        #expect(try JSONDecoder().decode(DerivationResult.self, from: bytes("kelvinWorkKey")).workKey.taskID == "fact-qualification")
        #expect(try JSONDecoder().decode([KGFact].self, from: bytes("factIntegerFraction")).first?.operationalBitmap == 1)
        #expect(try JSONDecoder().decode([KGFact].self, from: bytes("factIntegerExponent")).first?.templateBitmap == 100)
        #expect(try JSONDecoder().decode(DerivationResult.self, from: bytes("envelopeIntegerExponent")).createdAt == 100)
        let id = try #require(try JSONDecoder().decode([KGFact].self, from: bytes("nonASCIIFactId")).first?.id)
        #expect(id == "2s21c-fact-K")
        #expect(Array(id.utf8) != Array("2s21c-fact-K".utf8))
        // 2S21g: a null evidence quote or search projection reads as "" here
        // (`decodeIfPresent`), as Rust's `Value` read did.
        #expect(try JSONDecoder().decode([KGFact].self, from: bytes("factEvidenceQuoteNull")).first?.evidenceQuote == "")
        #expect(try JSONDecoder().decode([KGFact].self, from: bytes("factSearchProjectionNull")).first?.searchProjection == "")
    }

    /// `ReceivedJSON.confusableKeyScalars` is exactly the set of non-ASCII
    /// scalars whose canonical decomposition is all ASCII: the only scalars
    /// through which a non-ASCII key equals an ASCII one under `String ==`
    /// (an ASCII string is its own normal form, and a combining mark stays
    /// non-ASCII after decomposition).
    @Test("the confusable key scalars are every scalar that decomposes to ASCII")
    func theConfusableScalarsAreDerived() {
        var derived: Set<UInt32> = []
        for value in UInt32(0x80)...0x10FFFF {
            guard let scalar = Unicode.Scalar(value) else { continue }
            if String(scalar).decomposedStringWithCanonicalMapping.unicodeScalars.allSatisfy(\.isASCII) { derived.insert(value) }
        }
        #expect(derived == Set(ReceivedJSON.confusableKeyScalars.map(\.value)))
        #expect(derived == [0x212A, 0x037E, 0x1FEF])
    }

    /// The kind rule at identifier and integer positions (Rust reads facts
    /// from a `serde_json::Value`, where a non-string id is no id and a
    /// non-integer bitmap is 0), every bad escape form, and an escaped
    /// confusable key. Valid escapes, a negative and a 19-digit integer, and
    /// non-ASCII text outside identifiers pass. Rust twin:
    /// `identifier_and_integer_positions_hold_their_kind`,
    /// `bad_escapes_and_escaped_confusable_keys_are_refused`.
    @Test("identifier and integer positions hold their kind, and every bad escape is refused")
    func positionsHoldTheirKind() throws {
        let base = try Fixture.load().baseArtifact
        func with(_ old: String, _ new: String) -> Data {
            #expect(base.components(separatedBy: old).count == 2, "\(old)")
            return Data(base.replacingOccurrences(of: old, with: new).utf8)
        }
        let backslash = "\\"
        func escape(_ hex: String) -> String { backslash + "u" + hex }
        let id = #""id":"2s21c-fact""#, bitmap = #""operationalBitmap":0"#, subject = #""subject":"Ada""#
        let refused = [with(id, #""id":5"#), with(id, #""id":null"#), with(id, #""id":{}"#), with(id, #""id":["a"]"#),
                       with(bitmap, #""operationalBitmap":"0""#), with(bitmap, #""operationalBitmap":true"#),
                       with(bitmap, #""operationalBitmap":null"#), with(bitmap, #""operationalBitmap":-0.0"#),
                       with(bitmap, #""operationalBitmap":0E0"#), with(bitmap, #""operationalBitmap":[0]"#)]
            + [backslash + "x", escape("12"), escape("12G4"), escape("DC00"), escape("D800"), escape("D800") + escape("0041"),
               escape("D800") + "x", escape("DBFF") + escape("D800")].map { with(subject, subject + #","note":""# + $0 + #"""#) }
            + ReceivedJSON.confusableKeyScalars.flatMap { scalar in
                ["note\(scalar)", "note" + escape(String(format: "%04X", scalar.value)), "note" + escape(String(format: "%04x", scalar.value))]
                    .map { with(subject, subject + #",""# + $0 + #"":1"#) }
            }
        for bytes in refused {
            #expect(throws: DecodingError.self, "\(String(decoding: bytes, as: UTF8.self))") { try ReceivedJSON.check(bytes, as: .facts) }
        }
        // 2S21g: a number position takes any number literal form.
        let filedAt = #""filedAt":821692800.1229999"#
        let accepted = [with(bitmap, #""operationalBitmap":-1"#), with(bitmap, #""operationalBitmap":4611686018427387904"#),
                        with(filedAt, #""filedAt":8.216928e8"#), with(filedAt, #""filedAt":-1"#), with(filedAt, #""filedAt":0"#),
                        with(subject, subject + #","note":""# + escape("D83D") + escape("DE00") + " " + escape("00e9") + " "
                             + backslash + "n " + backslash + "/ " + escape("212A") + " \u{212A}" + #"""#),
                        with(subject, subject + #","note":""# + backslash + backslash + #"q""#)]
        for bytes in accepted {
            try ReceivedJSON.check(bytes, as: .facts)
            #expect(try GeniusLocusKit.receivedFacts(["facts-v1": bytes]).facts.count == 1)
        }
    }
}
