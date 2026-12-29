import Foundation
import Testing
import ServingLib

@Suite("JSON-RPC sorted keys")
struct JSONRPCSortedKeysTests {
    @Test func responseEncodingSortsEightKeysByUTF8Bytes() throws {
        let response = JSONRPCResponse.ok(.integer(8), .object([
            "k": .integer(1),
            "\u{1F600}": .integer(2),
            "B": .integer(3),
            "a": .integer(4),
            "0": .integer(5),
            "\u{E9}": .integer(6),
            "Z": .integer(7),
            "\u{FF61}": .integer(8),
        ]))
        let data = try response.encoded()
        let expected = "{\"jsonrpc\":\"2.0\",\"id\":8,\"result\":{\"0\":5,\"B\":3,\"Z\":7,\"a\":4,\"k\":1,\"\u{E9}\":6,\"\u{FF61}\":8,\"\u{1F600}\":2}}"
        #expect(Array(data) == Array(expected.utf8))
    }
}
