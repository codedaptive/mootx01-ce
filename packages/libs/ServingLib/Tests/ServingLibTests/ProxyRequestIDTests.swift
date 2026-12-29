import Foundation
import Testing
import ServingLib

@Suite struct ProxyRequestIDTests {
    @Test(arguments: [
        ("numericID", Data(#"{"jsonrpc":"2.0","id":42,"method":"tools/call","params":{}}"#.utf8), "42"),
        ("negative numeric id", Data(#"{"jsonrpc":"2.0","id":-7,"method":"x"}"#.utf8), "-7"),
        ("stringID", Data(#"{"jsonrpc":"2.0","id":"req-abc","method":"tools/call","params":{}}"#.utf8), #""req-abc""#),
        ("stringIDWithQuotes", Data(#"{"jsonrpc":"2.0","id":"req\"x","method":"tools/call","params":{}}"#.utf8), #""req\"x""#),
        ("string id with backslash", Data(#"{"jsonrpc":"2.0","id":"a\\b","method":"x"}"#.utf8), #""a\\b""#),
        ("string id LF and unicode", Data(("{\"jsonrpc\":\"2.0\",\"id\":\"a\\nb\\" + "u00e9\",\"method\":\"x\"}").utf8), "\"a\\nb\u{e9}\""),
        ("LF", Data(#"{"id":"a\nb"}"#.utf8), #""a\nb""#),
        ("CR", Data(#"{"id":"a\rb"}"#.utf8), #""a\rb""#),
        ("TAB", Data(#"{"id":"a\tb"}"#.utf8), #""a\tb""#),
        ("U+0001", Data(#"{"id":"a\u0001b"}"#.utf8), #""a\u0001b""#),
        ("U+001F", Data(#"{"id":"a\u001fb"}"#.utf8), #""a\u001fb""#),
        ("1.0", Data(#"{"id":1.0}"#.utf8), "1"),
        ("1.5", Data(#"{"id":1.5}"#.utf8), "1.5"),
        ("1e20", Data(#"{"id":1e20}"#.utf8), "1e+20"),
        ("1e400", Data(#"{"id":1e400}"#.utf8), "null"),
        ("escaped id key", Data([0x7b, 0x22, 0x5c]) + Data(#"u0069d":1.0}"#.utf8), "1"),
        ("int64 max plus one", Data(#"{"id":9223372036854775808}"#.utf8), "9223372036854775808"),
        ("large integer", Data(#"{"id":99999999999999999999}"#.utf8), "99999999999999999999"),
        ("int64 min minus one", Data(#"{"id":-9223372036854775809}"#.utf8), "-9223372036854775809"),
        ("BOM", Data([0xef, 0xbb, 0xbf]) + Data(#"{"id":1}"#.utf8), "null"),
        ("invalid UTF-8", Data(#"{"id":1,"params":""#.utf8) + Data([0xff]) + Data(#""}"#.utf8), "null"),
        ("nesting 128", Data((#"{"id":1,"params":"# + String(repeating: "[", count: 127) + "0" + String(repeating: "]", count: 127) + "}").utf8), "null"),
        ("notificationReturnsNil", Data(#"{"jsonrpc":"2.0","method":"notifications/cancelled"}"#.utf8), nil),
        ("null", Data(#"{"jsonrpc":"2.0","id":null,"method":"tools/call","params":{}}"#.utf8), "null"),
        ("true", Data(#"{"jsonrpc":"2.0","id":true,"method":"tools/call","params":{}}"#.utf8), "null"),
        ("false", Data(#"{"jsonrpc":"2.0","id":false,"method":"tools/call","params":{}}"#.utf8), "null"),
        ("object", Data(#"{"id":{}}"#.utf8), "null"),
        ("array id", Data(#"{"id":[1]}"#.utf8), "null"),
        ("top-level number", Data("5".utf8), "null"),
        ("top-level string", Data(#""x""#.utf8), "null"),
        ("top-level true", Data("true".utf8), "null"),
        ("top-level array", Data(#"[{"jsonrpc":"2.0","id":1,"method":"x"}]"#.utf8), "null"),
        ("malformed", Data("not json at all {{".utf8), "null"),
        ("empty", Data(), "null"),
    ] as [(String, Data, String?)])
    func proxyRequestIDTable(name: String, frame: Data, expected: String?) {
        #expect(proxyRequestID(of: frame) == expected, "\(name)")
    }
}
