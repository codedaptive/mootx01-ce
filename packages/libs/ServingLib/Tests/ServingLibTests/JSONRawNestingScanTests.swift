import Foundation
import Testing
import ServingLib

@Suite("JSON raw nesting scan")
struct JSONRawNestingScanTests {
    @Test func bracketsInsideAStringAreAccepted() throws {
        let text = "{\"a\":\"" + String(repeating: "[", count: 200)
            + String(repeating: "{", count: 200) + "\",\"a\":1}"
        #expect(try JSONValue.parse(Data(text.utf8)).objectValue != nil)
    }

    @Test func escapedQuoteKeepsBracketsInsideTheString() throws {
        let text = "{\"a\":\"\\\"" + String(repeating: "[", count: 200) + "\",\"a\":1}"
        #expect(try JSONValue.parse(Data(text.utf8)).objectValue != nil)
    }

    @Test func repeatedKeyWith127ContainersIsAccepted() throws {
        let text = "{\"a\":" + String(repeating: "[", count: 126)
            + String(repeating: "]", count: 126) + ",\"a\":1}"
        #expect(try JSONValue.parse(Data(text.utf8)).objectValue != nil)
    }

    @Test func repeatedKeyWith128ContainersDeepFirstIsRefused() {
        let text = "{\"a\":" + String(repeating: "[", count: 127)
            + String(repeating: "]", count: 127) + ",\"a\":1}"
        #expect(throws: JSONValueError.nestingTooDeep(deepestAccepted: 127)) {
            try JSONValue.parse(Data(text.utf8))
        }
    }

    @Test func repeatedKeyWith127ContainersDeepSecondIsAccepted() throws {
        let text = "{\"a\":1,\"a\":" + String(repeating: "[", count: 126)
            + String(repeating: "]", count: 126) + "}"
        #expect(try JSONValue.parse(Data(text.utf8)).objectValue != nil)
    }

    @Test func wideShallowArrayIsAccepted() throws {
        let text = "{\"a\":[" + Array(repeating: "[]", count: 200).joined(separator: ",") + "],\"a\":1}"
        #expect(try JSONValue.parse(Data(text.utf8)).objectValue != nil)
    }

    @Test func escapedBackslashEndsEscapeBeforeDeepValue() {
        let text = "{\"k\":\"\\\\\",\"k\":" + String(repeating: "[", count: 127)
            + String(repeating: "]", count: 127) + "}"
        #expect(throws: JSONValueError.nestingTooDeep(deepestAccepted: 127)) {
            try JSONValue.parse(Data(text.utf8))
        }
    }

    @Test func utf8BOMWith127ContainersIsRefusedAsNotUTF8() {
        let text = "{\"a\":" + String(repeating: "[", count: 126)
            + String(repeating: "]", count: 126) + ",\"a\":1}"
        let data = Data([0xEF, 0xBB, 0xBF]) + Data(text.utf8)
        #expect(throws: JSONValueError.notUTF8) { try JSONValue.parse(data) }
    }

    @Test func utf8BOMWith128ContainersIsRefusedAsNotUTF8() {
        let text = "{\"a\":1,\"a\":" + String(repeating: "[", count: 127)
            + String(repeating: "]", count: 127) + "}"
        let data = Data([0xEF, 0xBB, 0xBF]) + Data(text.utf8)
        #expect(throws: JSONValueError.notUTF8) { try JSONValue.parse(data) }
    }

    @Test func utf16LEBOMWith128ContainersIsRefusedAsNotUTF8() throws {
        let text = "{\"a\":1,\"a\":" + String(repeating: "[", count: 127)
            + String(repeating: "]", count: 127) + "}"
        let data = Data([0xFF, 0xFE]) + (try #require(text.data(using: .utf16LittleEndian)))
        #expect(throws: JSONValueError.notUTF8) { try JSONValue.parse(data) }
    }

    @Test func utf16BEBOMWith128ContainersIsRefusedAsNotUTF8() throws {
        let text = "{\"a\":1,\"a\":" + String(repeating: "[", count: 127)
            + String(repeating: "]", count: 127) + "}"
        let data = Data([0xFE, 0xFF]) + (try #require(text.data(using: .utf16BigEndian)))
        #expect(throws: JSONValueError.notUTF8) { try JSONValue.parse(data) }
    }

    @Test func utf32BEWith128ContainersIsRefusedAsNotUTF8() throws {
        let text = "{\"a\":1,\"a\":" + String(repeating: "[", count: 127)
            + String(repeating: "]", count: 127) + "}"
        let data = try #require(text.data(using: .utf32BigEndian))
        #expect(throws: JSONValueError.notUTF8) { try JSONValue.parse(data) }
    }
}
