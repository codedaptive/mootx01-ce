import Foundation
import Testing
import ServingLib

@Suite("JSON UTF-8 gate")
struct JSONUTF8GateTests {
    private let ping = #"{"jsonrpc":"2.0","id":1,"method":"ping"}"#

    @Test func utf16LEPingIsRefused() {
        let data = Data(ping.utf8.flatMap { [$0, 0x00] })
        #expect(throws: JSONValueError.notUTF8) { try JSONValue.parse(data) }
    }

    @Test func utf16LEBOMIsRefused() {
        let data = Data([0xFF, 0xFE]) + Data(ping.utf8.flatMap { [$0, 0x00] })
        #expect(throws: JSONValueError.notUTF8) { try JSONValue.parse(data) }
    }

    @Test func utf16BEBOMIsRefused() {
        let data = Data([0xFE, 0xFF]) + Data(ping.utf8.flatMap { [0x00, $0] })
        #expect(throws: JSONValueError.notUTF8) { try JSONValue.parse(data) }
    }

    @Test func utf32LEIsRefused() {
        let data = Data(ping.utf8.flatMap { [$0, 0x00, 0x00, 0x00] })
        #expect(throws: JSONValueError.notUTF8) { try JSONValue.parse(data) }
    }

    @Test func utf8BOMIsRefused() {
        let data = Data([0xEF, 0xBB, 0xBF]) + Data(ping.utf8)
        #expect(throws: JSONValueError.notUTF8) { try JSONValue.parse(data) }
    }

    @Test func invalidUTF8InStringIsRefused() {
        let data = Data(#"{"value":""#.utf8) + Data([0xFF]) + Data(#""}"#.utf8)
        #expect(throws: JSONValueError.notUTF8) { try JSONValue.parse(data) }
    }

    @Test func rawNULIsRefused() {
        let data = Data(#"{"value":""#.utf8) + Data([0x00]) + Data(#""}"#.utf8)
        #expect(throws: JSONValueError.notUTF8) { try JSONValue.parse(data) }
    }

    @Test func utf8PingIsAccepted() throws {
        #expect(try JSONValue.parse(Data(ping.utf8)) == .object([
            "jsonrpc": .string("2.0"), "id": .integer(1), "method": .string("ping")
        ]))
    }

    @Test func multibyteUTF8IsAccepted() throws {
        let data = Data(#"{"value":"é日本"}"#.utf8)
        #expect(try JSONValue.parse(data) == .object(["value": .string("é日本")]))
    }
}
