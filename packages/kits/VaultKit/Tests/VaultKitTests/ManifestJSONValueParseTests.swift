import Foundation
import Testing
@testable import VaultKit

@Suite("ManifestJSONValue.parse")
struct ManifestJSONValueParseTests {
    /// The JSON escape prefix (backslash, u), spliced in so each `\u` escape reaches
    /// the parser as six ASCII characters rather than as the character it names.
    private let u = "\\u"

    private func parse(_ json: String) throws -> ManifestJSONValue {
        try ManifestJSONValue.parse(Data(json.utf8))
    }

    @Test(arguments: [
        [0x7B, 0x22, 0x78, 0x22, 0x3A, 0x22, 0xFF, 0x22, 0x7D],
        [0x7B, 0x22, 0xFF, 0x22, 0x3A, 0x30, 0x7D],
        [0x22, 0xED, 0xA0, 0x80, 0x22],
        [0x22, 0xC0, 0xAF, 0x22],
    ]) func invalidUTF8Throws(bytes: [UInt8]) {
        #expect(throws: (any Error).self) { try ManifestJSONValue.parse(Data(bytes)) }
    }

    @Test func validMultibyteUTF8Parses() throws {
        let bytes: [UInt8] = [0x22, 0xC3, 0xA9, 0xF0, 0x9F, 0x98, 0x80, 0x22]
        #expect(try ManifestJSONValue.parse(Data(bytes)) == .string("é😀"))
    }

    @Test func surrogatePairDecodesToOneScalar() throws {
        #expect(try parse("\"\(u)D83D\(u)DE00\"") == .string("\u{1F600}"))
    }

    @Test func loneHighSurrogateThrows() {
        #expect(throws: (any Error).self) { try parse("\"\(u)D800\"") }
    }

    @Test func loneLowSurrogateThrows() {
        #expect(throws: (any Error).self) { try parse("\"\(u)DC00\"") }
    }

    @Test func highSurrogateWithoutLowThrows() {
        #expect(throws: (any Error).self) { try parse("\"\(u)D800A\"") }
    }

    @Test func highSurrogateFollowedByNonLowThrows() {
        #expect(throws: (any Error).self) { try parse("\"\(u)D800\(u)0041\"") }
    }

    @Test func escapesDecode() throws {
        let input = #""\" \\ \/ \b \f \n \r \t "# + "\(u)00E9\""
        #expect(try parse(input) == .string("\u{22} \u{5C} \u{2F} \u{08} \u{0C} \u{0A} \u{0D} \u{09} \u{E9}"))
    }

    @Test func numberTextKeptAsRead() throws {
        for text in ["0", "-0", "1E+5", "1e-400", "7.0", "123456789012345678901234567890", "3.141592653589793238462643383279"] {
            #expect(try parse(text) == .number(text))
        }
    }

    @Test func byteOrderMarkSkipped() throws {
        let data = Data([0xEF, 0xBB, 0xBF]) + Data(#"{"a":1}"#.utf8)
        #expect(try ManifestJSONValue.parse(data) == .object(["a": .number("1")]))
    }

    @Test func nestedValues() throws {
        let expected = ManifestJSONValue.object(["a": .array([.bool(true), .bool(false), .null, .object(["b": .string("c")])])])
        #expect(try parse(#"{"a":[true,false,null,{"b":"c"}]}"#) == expected)
    }

    @Test func firstDuplicateKeyWins() throws {
        #expect(try parse(#"{"x":1,"x":2}"#) == .object(["x": .number("1")]))
    }

    @Test func trailingGarbageThrows() {
        #expect(throws: (any Error).self) { try parse("{} x") }
    }

    @Test func surrogatePairSurvivesManifestRoundTrip() throws {
        let input = #"{"version":2,"exportedAt":"old","noteCount":0,"files":{},"u":""# + "\(u)D83D\(u)DE00\"}"
        let manifest = try VaultExportManifest.decode(Data(input.utf8))
        // U+1F600 in UTF-8 is F0 9F 98 80.
        let expected = Data(#"{"exportedAt":"old","files":{},"noteCount":0,"u":""#.utf8)
            + Data([0xF0, 0x9F, 0x98, 0x80])
            + Data(#"","version":2}"#.utf8)
        #expect(manifest.encoded() == expected)
    }
}
