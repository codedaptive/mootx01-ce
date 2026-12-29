// ConfigJSONTextTests.swift — the readability rule behind ConfigJSONText.
//
// ConfigJSONText is a copy of the rule FactExtractionKit's router applies to its
// own config (FactFinderRouter.swift, enum FactJSONKeys). The vectors below are
// the shipped router vectors, transcribed verbatim, so the copy must return the
// same verdicts on the same bytes:
//   - well-formed text: FactFinderRouterConformanceTests.swift:182-211
//     (Rust twin: fact_router_conformance.rs, well_formed_text_is_what_both_parsers_read_alike).
//   - repeated keys: FactFinderRouterConformanceTests.swift:298-302
//     (Rust twin: fact_router_conformance.rs :85-89, the five dup() lines).
// The Rust port runs the same vectors in its config_json::tests module
// (rust/src/config_json_tests.rs). The only spelling change is the type name:
// the shipped `FactJSONKeys.` is `ConfigJSONText.` here.

import Foundation
import Testing
@testable import MootProductIdentity

@Suite("ConfigJSONText readability rule")
struct ConfigJSONTextTests {

    /// The nesting limit is part of the rule: 64 levels of containers are read,
    /// and a 65th is refused (see the nesting vector in SettingsTests).
    @Test func maximumNestingIs64() {
        #expect(ConfigJSONText.maximumNesting == 64)
    }

    /// Shipped vectors: FactFinderRouterConformanceTests.swift:182-211, verbatim
    /// apart from the type name.
    @Test("Well formed is text both ports read alike; a key the repeat scan cannot decode is a refusal")
    func wellFormedTextIsWhatBothParsersReadAlike() throws {
        let limit = ConfigJSONText.maximumNesting
        let nested = String(repeating: "[", count: limit + 1) + String(repeating: "]", count: limit + 1)
        let atLimit = String(repeating: "[", count: limit) + String(repeating: "]", count: limit)
        var bad: [Data] = [try #require(#"{"a":1}"#.data(using: .utf16LittleEndian)), Data([0xEF, 0xBB, 0xBF]) + Data("{}".utf8),
                           Data(#"{"a":1,}"#.utf8), Data("[1,]".utf8), Data([0x7B, 0x01, 0x7D]), Data([0x7B, 0xFF, 0x7D]), Data(nested.utf8)]
        // Grammar a struct decoder skips in an unknown field: the strict parse refuses it.
        let grammar: [String] = [#"{"a":1.}"#, #"{"a":01}"#, #"{"a":"\x41"}"#, "{\"a\"}"]
        // Numbers past the bounds, which the rule refuses.
        let numbers: [String] = [#"{"a":-1e400}"#, #"{"a":-1e309}"#, #"{"a":1e301}"#, "[" + String(repeating: "9", count: 200) + "]",
                                 "[1e-1000]", "[0." + String(repeating: "0", count: 150) + "1]", "[0.123456789012345678]",
                                 "[123456789012345678]", "[0.0000000000000000000000001]",
                                 // With an exponent: more than 17 digit characters, or an exponent past 4 characters.
                                 "[0.000000000000000001e-200]", "[0.051348459678647693e256]", "[1e+0300]", "[1e00001]", "[1.5e-0001]",
                                 // Zero with an exponent.
                                 "[0e1]", "[0.00e5]", "[-0e5]"]
        bad += (grammar + numbers).map { Data($0.utf8) }
        for bad in bad {
            #expect(!ConfigJSONText.wellFormed(bad), "\([UInt8](bad).prefix(12))")
        }
        for good in [#"{"a":",}]","b":[1,2]}"#, "{\n\t\"a\": 1\r\n}", atLimit, #"{"a":"\"[,]"}"#,
                     #"[1e-300,-1e280,0.2,0.046124636818171603,12345678901234567,0.0,-0,1E+2,"1e400"]"#,
                     #"[1e0300,1e+001,0.1234567890123456e-5]"#] {
            #expect(ConfigJSONText.wellFormed(Data(good.utf8)), "\(good.prefix(40))")
        }
        // A key whose escape does not decode answers true: its repeats cannot be compared.
        #expect(ConfigJSONText.hasDuplicate(Data(#"{"\q":1}"#.utf8)))
        #expect(!ConfigJSONText.hasDuplicate(Data(#"{"a":1,"b":2}"#.utf8)))
    }

    /// Shipped vectors: FactFinderRouterConformanceTests.swift:298-302, verbatim
    /// apart from the type name. The five `dup` lines are the Rust twin's
    /// fact_router_conformance.rs :85-89.
    @Test("A repeated key is refused at any depth and after unescaping; distinct bytes are not a repeat")
    func repeatedKeysAreRefusedAtAnyDepthAndAfterUnescaping() {
        let dup = { (text: String) in ConfigJSONText.hasDuplicate(Data(text.utf8)) }
        #expect(dup(#"{"a":1,"a":2}"#))
        #expect(dup(#"{"a":1,"\u0061":2}"#))                 // the same key once unescaped
        #expect(dup(#"{"x":[{"b":1},{"c":{"d":1,"d":2}}]}"#))   // in a nested object
        #expect(!dup(#"{"a":{"a":1},"b":["a","a"],"c":"a"}"#))  // other objects, array strings, values
        #expect(!dup(#"{"e\u0301":1,"\u00e9":2}"#))          // canonically equivalent, distinct bytes
    }

    /// `readable` is the rule the config readers use: well-formed text with no
    /// repeated key. It answers about the text, not the shape, so a top-level
    /// array is readable.
    @Test func readableNeedsWellFormedTextWithNoRepeatedKey() {
        #expect(!ConfigJSONText.readable(Data()))
        #expect(!ConfigJSONText.readable(Data("  \n".utf8)))
        #expect(!ConfigJSONText.readable(Data(#"{"a":1,"a":2}"#.utf8)))
        #expect(ConfigJSONText.readable(Data(#"{"a":1}"#.utf8)))
        #expect(ConfigJSONText.readable(Data("[1]".utf8)))
    }
}
