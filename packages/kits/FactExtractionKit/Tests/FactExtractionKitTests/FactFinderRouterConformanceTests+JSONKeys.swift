import Darwin
import Foundation
import Testing
import FactExtractionKit
import FactExtractionKitTestSupport

extension FactFinderRouterConformanceTests {
    /// Rust: `well_formed_text_is_what_both_parsers_read_alike`.
    @Test("Well formed is text both ports read alike; a key the repeat scan cannot decode is a refusal")
    func wellFormedTextIsWhatBothParsersReadAlike() throws {
        let limit = FactJSONKeys.maximumNesting
        let nested = String(repeating: "[", count: limit + 1) + String(repeating: "]", count: limit + 1)
        let atLimit = String(repeating: "[", count: limit) + String(repeating: "]", count: limit)
        var bad: [Data] = [try #require(#"{"a":1}"#.data(using: .utf16LittleEndian)), Data([0xEF, 0xBB, 0xBF]) + Data("{}".utf8),
                           Data(#"{"a":1,}"#.utf8), Data("[1,]".utf8), Data([0x7B, 0x01, 0x7D]), Data([0x7B, 0xFF, 0x7D]), Data(nested.utf8)]
        // Grammar a struct decoder skips in an unknown field: the strict parse refuses it.
        let grammar: [String] = [#"{"a":1.}"#, #"{"a":01}"#, #"{"a":"\x41"}"#, "{\"a\"}"]
        // Numbers past the bounds both parsers read alike.
        let numbers: [String] = [#"{"a":-1e400}"#, #"{"a":-1e309}"#, #"{"a":1e301}"#, "[" + String(repeating: "9", count: 200) + "]",
                                 "[1e-1000]", "[0." + String(repeating: "0", count: 150) + "1]", "[0.123456789012345678]",
                                 "[123456789012345678]", "[0.0000000000000000000000001]",
                                 // With an exponent: more than 17 digit characters, or an exponent past 4 characters.
                                 "[0.000000000000000001e-200]", "[0.051348459678647693e256]", "[1e+0300]", "[1e00001]", "[1.5e-0001]",
                                 // Zero with an exponent.
                                 "[0e1]", "[0.00e5]", "[-0e5]"]
        bad += (grammar + numbers).map { Data($0.utf8) }
        for bad in bad {
            #expect(!FactJSONKeys.wellFormed(bad), "\([UInt8](bad).prefix(12))")
        }
        for good in [#"{"a":",}]","b":[1,2]}"#, "{\n\t\"a\": 1\r\n}", atLimit, #"{"a":"\"[,]"}"#,
                     #"[1e-300,-1e280,0.2,0.046124636818171603,12345678901234567,0.0,-0,1E+2,"1e400"]"#,
                     #"[1e0300,1e+001,0.1234567890123456e-5]"#] {
            #expect(FactJSONKeys.wellFormed(Data(good.utf8)), "\(good.prefix(40))")
        }
        // A key whose escape does not decode answers true: its repeats cannot be compared.
        #expect(FactJSONKeys.hasDuplicate(Data(#"{"\q":1}"#.utf8)))
        #expect(!FactJSONKeys.hasDuplicate(Data(#"{"a":1,"b":2}"#.utf8)))
    }

    /// Rust: `a_router_config_not_well_formed_is_refused`.
    @Test("A router config both parsers do not read alike is refused before it is decoded")
    func aRouterConfigNotWellFormedIsRefused() async throws {
        try await offPool {
            let url = TemplateProjectionConformanceTests.conformance.appendingPathComponent("kgf_router_config_v2.json")
            let text = try String(contentsOf: url, encoding: .utf8)
            var trimmed = text.trimmingCharacters(in: .whitespacesAndNewlines)
            trimmed.removeLast()
            let limit = FactJSONKeys.maximumNesting
            for damaged in ["\u{FEFF}" + text, trimmed + ",}",
                            trimmed + #","x":"# + String(repeating: "[", count: limit) + String(repeating: "]", count: limit) + "}"] {
                #expect(throws: FactExtractionError.invalidRequest("invalid finder router")) { try FactRouterConfig(data: Data(damaged.utf8)) }
            }
            #expect(try FactRouterConfig(data: Data(text.utf8)).ceiling >= 1)
        }
    }

    /// Rust: `a_router_config_number_length_bound_is_twenty_four_digits`.
    @Test("A router config accepts twenty-four number digits and refuses twenty-five")
    func aRouterConfigNumberLengthBoundIsTwentyFourDigits() throws {
        let url = TemplateProjectionConformanceTests.conformance.appendingPathComponent("kgf_router_config_v2.json")
        let text = try String(contentsOf: url, encoding: .utf8)
        var trimmed = text.trimmingCharacters(in: .whitespacesAndNewlines)
        trimmed.removeLast()
        // One significant digit stays below the 17-digit bound, with no exponent token.
        // Effective exponents -23 and -24 stay within ±300. Valid JSON in an accepted
        // unknown top-level key isolates the number's digit-character length bound.
        let accepted = "0.00000000000000000000001"
        let refused = "0.000000000000000000000001"
        #expect(accepted.filter { $0 >= "0" && $0 <= "9" }.count == 24,
                "24 digits accepted: literal has 24 digit characters")
        #expect(accepted.filter { $0 >= "1" && $0 <= "9" }.count == 1,
                "24 digits accepted: literal has one nonzero digit")
        #expect(!accepted.contains("e") && !accepted.contains("E"),
                "24 digits accepted: literal has no exponent token")
        #expect(refused.filter { $0 >= "0" && $0 <= "9" }.count == 25,
                "25 digits refused: literal has 25 digit characters")
        #expect(refused.filter { $0 >= "1" && $0 <= "9" }.count == 1,
                "25 digits refused: literal has one nonzero digit")
        #expect(!refused.contains("e") && !refused.contains("E"),
                "25 digits refused: literal has no exponent token")
        #expect(try FactRouterConfig(data: Data((trimmed + #","x":"# + accepted + "}").utf8)).ceiling >= 1,
                "24 digits accepted: router config decodes")
        #expect(throws: FactExtractionError.invalidRequest("invalid finder router"),
                "25 digits refused: router config rejects the number") {
            try FactRouterConfig(data: Data((trimmed + #","x":"# + refused + "}").utf8))
        }
    }

    @Test func repeatedKeysIdsAndUnknownTemplatesAreRefused() throws {
        let dup = { (text: String) in FactJSONKeys.hasDuplicate(Data(text.utf8)) }
        #expect(dup(#"{"a":1,"a":2}"#))
        #expect(dup(#"{"a":1,"\u0061":2}"#))                 // the same key once unescaped
        #expect(dup(#"{"x":[{"b":1},{"c":{"d":1,"d":2}}]}"#))   // in a nested object
        #expect(!dup(#"{"a":{"a":1},"b":["a","a"],"c":"a"}"#))  // other objects, array strings, values
        #expect(!dup(#"{"e\u0301":1,"\u00e9":2}"#))          // canonically equivalent, distinct bytes
        #expect(FactRouterID.valid("fact_gliclass_plain_s42"))
        for id in ["", "Fact", "a-b", "a/b", "..", "é", "a b"] { #expect(!FactRouterID.valid(id), "\(id)") }
        let group = try Self.config().groups["fact"]!
        #expect(FactFinderRouter.bin(template: "not_a_template", bytes: [:], group: group, mode: .bins) == nil)
        #expect(FactFinderRouter.bin(template: "not_a_template", bytes: [:], group: group, mode: .curves) == nil)
    }

    /// The repeated-key scan is linear in the key count: received derivation
    /// bytes (GeniusLocusKit `ReceivedJSON`) reach it from a peer, so a scan
    /// that copies its key set once per key would be quadratic on input a
    /// peer controls.
    ///
    /// Timed rather than counted. The quadratic failure this guards against
    /// is a copy-on-write copy of the whole key set, which does the same
    /// number of insertions as the linear scan; a count of set operations
    /// would read the same for both. Only time spent scanning sees the copy.
    ///
    /// The numbers: 10,000 keys against 160,000 keys, a 16x size gap. A
    /// linear scan takes about 16x as long on the large object; a quadratic
    /// one about 256x. The bound of 40 sits 2.5x above linear and 6.4x below
    /// quadratic (S-330). Each size takes the fastest of 5 runs. The scans run
    /// on a dedicated thread, whose CPU clock counts only the time it runs,
    /// so other work preempting it does not add to the measurement (S-354).
    @Test func duplicateScanIsLinearInTheKeyCount() async throws {
        // slow: ten full scans, five each over 10,000 and 160,000 keys with every key decoded; the margin between linear and quadratic is unproven below these sizes.
        try await offPool {
            func object(_ count: Int) -> Data {
                Data(("{" + (0..<count).map { "\"k\($0)\":0" }.joined(separator: ",") + "}").utf8)
            }
            func fastest(_ data: Data) -> Double {
                (0..<5).map { _ in
                    let start = clock_gettime_nsec_np(CLOCK_THREAD_CPUTIME_ID)
                    #expect(!FactJSONKeys.hasDuplicate(data))
                    return Double(clock_gettime_nsec_np(CLOCK_THREAD_CPUTIME_ID) - start) / 1_000_000_000
                }.min()!
            }
            let small = fastest(object(10_000)), large = fastest(object(160_000))
            #expect(large / small < 40.0, "10k keys \(small) seconds, 160k keys \(large) seconds, ratio \(large / small)")
        }
    }
}
