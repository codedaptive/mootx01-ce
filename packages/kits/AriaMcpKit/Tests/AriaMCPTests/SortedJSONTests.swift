import Foundation
import Testing
@testable import AriaMCP

@Suite("SortedJSON")
struct SortedJSONTests {
    private struct Nested: Encodable {
        let beta: Int
        let alpha: Int
    }

    private struct ReverseKeys: Encodable {
        let zulu: Int
        let yankee: Int
        let xray: Nested
        let whiskey: Int
        let victor: Int
    }

    @Test func encodesKeysDeclaredInReverseInSortedOrder() throws {
        let value = ReverseKeys(zulu: 1, yankee: 2, xray: Nested(beta: 3, alpha: 4), whiskey: 5, victor: 6)
        let expected = Data(#"{"victor":6,"whiskey":5,"xray":{"alpha":4,"beta":3},"yankee":2,"zulu":1}"#.utf8)
        for _ in 0..<20 {
            #expect(try SortedJSON.encode(value) == expected)
        }
    }

    @Test func encodesSlashesUnescaped() throws {
        let value = ["name": "Field notes/2026"]
        #expect(try SortedJSON.encode(value) == Data(#"{"name":"Field notes/2026"}"#.utf8))
    }

    @Test func outputFormattingIncludesWithoutEscapingSlashes() {
        #expect(SortedJSON.outputFormatting.contains(.withoutEscapingSlashes))
    }

    @Test func outputFormattingIncludesSortedKeys() {
        #expect(SortedJSON.outputFormatting.contains(.sortedKeys))
    }
}
