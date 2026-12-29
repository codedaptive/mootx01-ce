// WireJSONScanTests.swift
//
// QUEUEKIT_SPEC C-9 in Swift beyond the shared fixture's top-level rows:
// `CodableValue` reads a number as `.int` only when it was written as an
// integer at every depth, through arrays and objects, with keys that look
// like array indices, and under duplicate keys (the first wins). These cases
// exercise the position map (`WireNumberForms`) directly.

import Foundation
import Testing
@testable import QueueKit

@Suite("Wire JSON pre-scan and number forms (QUEUEKIT_SPEC C-9)")
struct WireJSONScanTests {

    static func job(extensions: String) -> Data {
        Data((#"{"extensions":"# + extensions + #","id":"j1","payload":"cA","priority":50,"stream_id":"s","submitted_at":{"logical_count":0,"node_id":1,"physical_time":1}}"#).utf8)
    }

    @Test("nested numbers keep their written form through arrays and objects")
    func nestedNumbersKeepTheirForm() throws {
        let j = try WireFormat.decoder.decode(Job.self, from: Self.job(extensions:
            #"{"o":{"k":[1.0,2,{"d":3e0,"i":4}]},"a":[[5.0],[6]]}"#))
        #expect(j.extensions["o"] == .object(["k": .array([.double(1), .int(2),
            .object(["d": .double(3), "i": .int(4)])])]))
        #expect(j.extensions["a"] == .array([.array([.double(5)]), .array([.int(6)])]))
    }

    @Test("a key that looks like an index is a key; an index under an object is not confused with it")
    func indexLookingKeys() throws {
        let j = try WireFormat.decoder.decode(Job.self, from: Self.job(extensions:
            #"{"0":[1.0,7],"Index 0":2,"1":{"0":8.5,"1":9}}"#))
        #expect(j.extensions["0"] == .array([.double(1), .int(7)]))
        #expect(j.extensions["Index 0"] == .int(2))
        #expect(j.extensions["1"] == .object(["0": .double(8.5), "1": .int(9)]))
    }

    @Test("under duplicate keys the first occurrence's form is the one read")
    func duplicateKeysReadTheFirstForm() throws {
        let first = try WireFormat.decoder.decode(Job.self, from: Self.job(extensions: #"{"k":1,"k":2.0}"#))
        #expect(first.extensions["k"] == .int(1))
        let second = try WireFormat.decoder.decode(Job.self, from: Self.job(extensions: #"{"k":2.0,"k":1}"#))
        #expect(second.extensions["k"] == .double(2))
        let nested = try WireFormat.decoder.decode(Job.self, from: Self.job(extensions:
            #"{"o":{"k":1},"o":{"k":1.0}}"#))
        #expect(nested.extensions["o"] == .object(["k": .int(1)]))
    }

    @Test("stored extensions (the PersistenceKit row) read with the same rule, rooted at the extensions object")
    func storedExtensionsUseTheSameRule() throws {
        let exts = try WireFormat.decoder.decode([String: CodableValue].self,
                                                 from: Data(#"{"f":1.0,"n":1,"u":-1e-400}"#.utf8))
        #expect(exts["f"] == .double(1))
        #expect(exts["n"] == .int(1))
        #expect(exts["u"] == .double(0))
    }

    @Test("the map does not grow with integers in an array: only containers and exceptions are recorded")
    func integersInAnArrayAreNotRecorded() throws {
        let numbers = Array(repeating: "1", count: 1_000).joined(separator: ",")
        let forms = try WireJSONScan.scan(Data(("{\"k\":[" + numbers + "]}").utf8))
        #expect(forms.recordedCount == 1, "the array alone, not 1 000 numbers: \(forms.recordedCount)")
        let mixed = try WireJSONScan.scan(Data(#"{"k":[1,2.5,3]}"#.utf8))
        #expect(mixed.recordedCount == 2, "the array and the fractional number")
    }

    @Test("a fractional number longer than 16 KB that underflows reads as 0.0, one that overflows is refused")
    func longNumberText() throws {
        let zeros = String(repeating: "0", count: 16_400)
        let under = try WireFormat.decoder.decode(Job.self, from: Self.job(extensions: "{\"k\":0." + zeros + "1e-300}"))
        #expect(under.extensions["k"] == .double(0))
        // The fallback is right only because Foundation reads every in-range
        // number first: a long in-range text must never reach it.
        let inRange = try WireFormat.decoder.decode(Job.self, from: Self.job(extensions: "{\"k\":0.5" + zeros + "}"))
        #expect(inRange.extensions["k"] == .double(0.5))
        #expect(throws: DecodingError.self) {
            _ = try WireFormat.decoder.decode(Job.self, from: Self.job(extensions: "{\"k\":1." + zeros + "1e400}"))
        }
    }

    @Test("a bare number at the root keeps its written form too")
    func rootNumber() throws {
        #expect(try WireFormat.decoder.decode(CodableValue.self, from: Data("1.0".utf8)) == .double(1))
        #expect(try WireFormat.decoder.decode(CodableValue.self, from: Data("1".utf8)) == .int(1))
    }

    @Test("a plain JSONDecoder carries no number text, so it reads an integral number as .int")
    func plainDecoderHasNoNumberText() throws {
        let exts = try JSONDecoder().decode([String: CodableValue].self, from: Data(#"{"f":1.0}"#.utf8))
        #expect(exts["f"] == .int(1))
    }

    @Test("forms Foundation accepts and the other ports refuse are refused, in any position")
    func lenientFormsAreRefused() {
        let good = Self.job(extensions: "{}")
        var bom = Data([0xEF, 0xBB, 0xBF]); bom.append(good)
        let text = String(decoding: good, as: UTF8.self)
        for (label, data) in [
            ("bom", bom),
            ("utf16le", text.data(using: .utf16LittleEndian)!),
            ("utf16 with bom", text.data(using: .utf16)!),
            ("utf32", text.data(using: .utf32)!),
            ("object comma", Self.job(extensions: #"{"k":{"a":1,},"b":2}"#)),
            ("array comma", Self.job(extensions: #"{"k":[[1,],2]}"#)),
            ("unknown key comma", Data(text.replacingOccurrences(of: #""id":"j1""#, with: #""zz":{"a":1,},"id":"j1""#).utf8)),
        ] {
            #expect(throws: DecodingError.self, "\(label)") { _ = try WireFormat.decoder.decode(Job.self, from: data) }
        }
        #expect(throws: DecodingError.self) { _ = try WireFormat.decoder.decode(SignalFile.self, from: Data("[1,]".utf8)) }
        // The refusal names a position, never the file's text.
        do {
            _ = try WireFormat.decoder.decode(Job.self, from: Self.job(extensions: #"{"secret-value":1,}"#))
            Issue.record("accepted")
        } catch {
            #expect(!"\(error)".contains("secret-value"))
        }
    }

    // slow: a 300 KB key over about 175,000 numbers in a 1 MB file lets the 60 s gate distinguish
    // a linear scan from a quadratic one; the gate is about 9x the 6.6 s recorded under load (S-330).
    @Test("the scan and the lookups stay linear on a 1 MB file of numbers under a long key")
    func linearOnAHostileFile() throws {
        // A 300 KB key over an array of about 175 000 numbers written `1.0`:
        // a lookup that re-hashed the key per number would hash about 5e10
        // bytes. Linear, the decode takes a few seconds in a debug build.
        let key = String(repeating: "k", count: 300_000)
        let numbers = Array(repeating: "1.0", count: 175_000).joined(separator: ",")
        let data = Self.job(extensions: "{\"" + key + "\":[" + numbers + "]}")
        #expect(data.count > 1_000_000)
        let started = ContinuousClock.now
        let j = try WireFormat.decoder.decode(Job.self, from: data)
        let elapsed = ContinuousClock.now - started
        guard case .array(let values)? = j.extensions[key] else { Issue.record("not an array"); return }
        #expect(values.count == 175_000 && values.allSatisfy { $0 == .double(1) })
        // The margin keeps a loaded machine from failing a linear scan.
        #expect(elapsed < .seconds(60), "decode took \(elapsed)")
    }


    @Test("keys equal under NFC but written differently are refused in any object; the same scalars are a duplicate")
    func canonicallyEqualKeys() throws {
        // "\u{E9}" is NFC e-acute, "e\u{301}" its NFD form; both raw UTF-8
        // and JSON escapes are compared after unescaping.
        for ext in ["{\"\u{E9}\":1,\"e\u{301}\":2}",
                    #"{"\u00e9":1,"e\u0301":2}"#,
                    #"{"o":[{"K":1,"\u212a":2}]}"#,
                    #"{"z":{},"z":{"\uac00":1,"\u1100\u1161":2}}"#] {
            #expect(throws: DecodingError.self, "\(ext)") {
                _ = try WireJSONScan.scan(Self.job(extensions: ext))
            }
        }
        // The same scalars, raw and escaped: a duplicate, the first read.
        let dup = try WireFormat.decoder.decode(Job.self, from: Self.job(extensions: "{\"\u{E9}\":1,\"\\u00e9\":2}"))
        #expect(dup.extensions == ["\u{E9}": .int(1)])
        // Equal under NFC but in two objects: both read.
        let two = try WireFormat.decoder.decode(Job.self, from: Self.job(extensions: "{\"a\":{\"\u{E9}\":1},\"b\":{\"e\u{301}\":2}}"))
        #expect(two.extensions.count == 2)
    }

    // slow: a 512 KB key over 170,000 `-0`s, plus the deepest nesting, lets the 60 s gate distinguish
    // a linear scan from a quadratic one; the gate is about 9x the 6.4 s recorded under load (S-330).
    @Test("-0s under a long key and at the deepest nesting stay linear and read as integer 0")
    func negativeZerosStayLinear() throws {
        let key = String(repeating: "k", count: 512 * 1024)
        let zeros = Array(repeating: "-0", count: 170_000).joined(separator: ",")
        let wide = Self.job(extensions: "{\"" + key + "\":[" + zeros + "]}")
        let level = Array(repeating: "-0", count: 100).joined(separator: ",")
        let deepExtras = String(repeating: "[" + level + ",", count: 510) + "0" + String(repeating: "]", count: 510)
        let deep = Data(String(decoding: Self.job(extensions: "{}"), as: UTF8.self)
            .replacingOccurrences(of: #""extensions":{}"#, with: #""extensions":{},"zz":"# + deepExtras).utf8)
        let started = ContinuousClock.now
        let j = try WireFormat.decoder.decode(Job.self, from: wide)
        _ = try WireFormat.decoder.decode(Job.self, from: deep)
        let elapsed = ContinuousClock.now - started
        guard case .array(let values)? = j.extensions[key] else { Issue.record("not an array"); return }
        #expect(values.count == 170_000 && values.allSatisfy { $0 == .int(0) })
        // The margin keeps a loaded machine from failing a linear scan.
        #expect(elapsed < .seconds(60), "decode took \(elapsed)")
    }
}
