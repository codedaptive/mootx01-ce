import Foundation
import Testing
import ServingLib
import ServingLibTestSupport

@Suite("JSON-RPC envelope")
struct JSONRPCTests {

    @Test func testDecodeRequestWithStringID() throws {
        let frame: JSONValue = .object([
            "jsonrpc": .string("2.0"),
            "id": .string("req-1"),
            "method": .string("ping"),
        ])
        let request = try #require(JSONRPCRequest.decode(frame))
        #expect(request.method == "ping")
        #expect(request.id == .string("req-1"))
        #expect(!request.isNotification)
    }

    @Test func testDecodeNotificationHasNoID() throws {
        let frame: JSONValue = .object([
            "jsonrpc": .string("2.0"),
            "method": .string("notifications/initialized"),
        ])
        let request = try #require(JSONRPCRequest.decode(frame))
        #expect(request.isNotification)
        #expect(request.id == nil)
    }

    @Test func testDecodeRejectsWrongVersion() {
        let frame: JSONValue = .object([
            "jsonrpc": .string("1.0"),
            "id": .integer(1),
            "method": .string("ping"),
        ])
        #expect(JSONRPCRequest.decode(frame) == nil)
    }

    @Test(arguments: [
        (
            JSONRPCResponse.ok(.integer(1), .object(["ok": .bool(true)])),
            #"{"jsonrpc":"2.0","id":1,"result":{"ok":true}}"#
        ),
        (
            JSONRPCResponse.failure(
                .integer(1),
                JSONRPCError(code: JSONRPCErrorCode.methodNotFound, message: "no such method")
            ),
            #"{"jsonrpc":"2.0","id":1,"error":{"code":-32601,"message":"no such method"}}"#
        ),
        (
            JSONRPCResponse.failure(
                .string("a"),
                JSONRPCError(
                    code: JSONRPCErrorCode.invalidParams,
                    message: "m",
                    data: .object(["k": .integer(1)])
                )
            ),
            #"{"jsonrpc":"2.0","id":"a","error":{"code":-32602,"message":"m","data":{"k":1}}}"#
        ),
        (
            JSONRPCResponse.failure(
                .null,
                JSONRPCError(code: JSONRPCErrorCode.parseError, message: "Parse error")
            ),
            #"{"jsonrpc":"2.0","id":null,"error":{"code":-32700,"message":"Parse error"}}"#
        ),
        (
            JSONRPCResponse.ok(.double(0.1), .double(1.0)),
            #"{"jsonrpc":"2.0","id":0.10000000000000001,"result":1}"#
        ),
        (
            JSONRPCResponse.failure(
                .integer(4),
                JSONRPCError(code: JSONRPCErrorCode.internalError, message: "m", data: .null)
            ),
            #"{"jsonrpc":"2.0","id":4,"error":{"code":-32603,"message":"m","data":null}}"#
        ),
        (
            JSONRPCResponse.failure(
                .integer(3),
                JSONRPCError(code: JSONRPCErrorCode.internalError, message: "m", data: .double(18_446_744_073_709_551_616))
            ),
            #"{"jsonrpc":"2.0","id":3,"error":{"code":-32603,"message":"m","data":1.8446744073709552e+19}}"#
        ),
        (
            JSONRPCResponse.ok(.integer(2), .object(["b": .integer(1), "a": .integer(2)])),
            #"{"jsonrpc":"2.0","id":2,"result":{"a":2,"b":1}}"#
        ),
        (
            JSONRPCResponse.ok(
                .integer(5),
                .object([
                    "b": .object(["d": .integer(1), "c": .array([.object(["f": .integer(1), "e": .integer(2)])])]),
                    "a": .integer(2),
                ])
            ),
            #"{"jsonrpc":"2.0","id":5,"result":{"a":2,"b":{"c":[{"e":2,"f":1}],"d":1}}}"#
        ),
        (
            JSONRPCResponse.ok(.integer(6), .object(["a": .integer(1), "B": .integer(2)])),
            #"{"jsonrpc":"2.0","id":6,"result":{"B":2,"a":1}}"#
        ),
        (
            JSONRPCResponse.ok(.integer(7), .object(["\u{1F600}": .integer(1), "\u{FF61}": .integer(2)])),
            #"{"jsonrpc":"2.0","id":7,"result":{"｡":2,"😀":1}}"#
        ),
    ])
    func responseEncodingWritesContractBytes(response: JSONRPCResponse, expected: String) throws {
        let data = try response.encoded()
        #expect(String(decoding: data, as: UTF8.self) == expected)
    }

    @Test(arguments: [
        (
            JSONRPCRequest(id: .integer(1), method: "ping", params: nil),
            #"{"jsonrpc":"2.0","id":1,"method":"ping"}"#
        ),
        (
            JSONRPCRequest(id: nil, method: "notifications/initialized", params: nil),
            #"{"jsonrpc":"2.0","method":"notifications/initialized"}"#
        ),
        (
            JSONRPCRequest(id: .string("a"), method: "tools/call", params: .object(["k": .double(0.1)])),
            #"{"jsonrpc":"2.0","id":"a","method":"tools/call","params":{"k":0.10000000000000001}}"#
        ),
        (
            JSONRPCRequest(id: .null, method: "m", params: nil),
            #"{"jsonrpc":"2.0","id":null,"method":"m"}"#
        ),
    ])
    func requestEncodingWritesContractBytes(request: JSONRPCRequest, expected: String) throws {
        let data = try request.encoded()
        #expect(String(decoding: data, as: UTF8.self) == expected)
    }

    @Test func uint64MaxParsesAsDouble() throws {
        #expect(try JSONValue.parse(Data("18446744073709551615".utf8)) == .double(18_446_744_073_709_551_616))
    }

    @Test func controlCharactersEscapeAsTheRustTwinWrites() throws {
        let value = JSONValue.object(["s\n": .string("a\"b\\c\n\t\r\u{8}\u{c}\u{1}\u{1f}/é\u{7f}")])
        let expected = #"{"s\n":"a\"b\\c\n\t\r\b\f\u0001\u001f/é\#u{7f}"}"#
        #expect(String(decoding: try value.encoded(), as: UTF8.self) == expected)
    }

    @Test func testJSONValueRoundTrip() throws {
        let value: JSONValue = .object([
            "name": .string("aria-mcp"),
            "count": .integer(7),
            "ratio": .double(0.5),
            "flag": .bool(true),
            "absent": .null,
            "items": .array([.string("a"), .string("b")]),
        ])
        let encoded = try value.encoded()
        let decoded = try JSONValue.parse(encoded)
        #expect(decoded == value)
    }

    @Test func nonFiniteDoubleEncodesAsNull() throws {
        let value: JSONValue = .object([
            "inf": .double(.infinity), "neg": .double(-.infinity), "nan": .double(.nan), "one": .double(1.5),
        ])
        let decoded = try JSONValue.parse(try value.encoded())
        #expect(decoded == .object(["inf": .null, "neg": .null, "nan": .null, "one": .double(1.5)]))
    }

    @Test func integerValueReturnsNilForOutOfRangeDouble() {
        let v: JSONValue = .double(1e100)
        #expect(v.integerValue == nil)
    }

    @Test func integerValueReturnsNilForNegativeOutOfRangeDouble() {
        let v: JSONValue = .double(-1e100)
        #expect(v.integerValue == nil)
    }

    @Test func integerValueReturnsNilForPositiveInfinity() {
        let v: JSONValue = .double(Double.infinity)
        #expect(v.integerValue == nil)
    }

    @Test func integerValueReturnsNilForFractionalDouble() {
        let v: JSONValue = .double(42.5)
        #expect(v.integerValue == nil)
    }

    @Test func integerValueReturnsSomeForWholeDouble() {
        let v: JSONValue = .double(42.0)
        #expect(v.integerValue == 42)
    }

    struct ShapeRow: Sendable, CustomTestStringConvertible {
        let name: String
        let body: Data
        let expected: Bool
        var testDescription: String { name }
    }

    @Test(arguments: [
        ShapeRow(name: "result object", body: Data(#"{"jsonrpc":"2.0","id":1,"result":{"ok":true}}"#.utf8), expected: true),
        ShapeRow(name: "error object", body: Data(#"{"jsonrpc":"2.0","id":"a","error":{"code":-32601,"message":"x"}}"#.utf8),
                 expected: true),
        ShapeRow(name: "id null with error", body: Data(#"{"jsonrpc":"2.0","id":null,"error":{"code":-32700,"message":"x"}}"#.utf8),
                 expected: true),
        ShapeRow(name: "missing jsonrpc", body: Data(#"{"id":1,"result":{}}"#.utf8), expected: false),
        ShapeRow(name: "jsonrpc 1.0", body: Data(#"{"jsonrpc":"1.0","id":1,"result":{}}"#.utf8), expected: false),
        ShapeRow(name: "jsonrpc number", body: Data(#"{"jsonrpc":2.0,"id":1,"result":{}}"#.utf8), expected: false),
        ShapeRow(name: "no id", body: Data(#"{"jsonrpc":"2.0","result":{}}"#.utf8), expected: false),
        ShapeRow(name: "both result and error",
                 body: Data(#"{"jsonrpc":"2.0","id":1,"result":{},"error":{"code":1,"message":"x"}}"#.utf8), expected: false),
        ShapeRow(name: "neither (request)", body: Data(#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#.utf8), expected: false),
        ShapeRow(name: "top-level array", body: Data(#"[{"jsonrpc":"2.0","id":1,"result":{}}]"#.utf8), expected: false),
        ShapeRow(name: "not json", body: Data("not json".utf8), expected: false),
        ShapeRow(name: "invalid UTF-8", body: Data([0xff, 0xfe]), expected: false),
        ShapeRow(name: "empty", body: Data(), expected: false),
    ])
    func proxyIsJSONRPCResponseShape(row: ShapeRow) {
        #expect(proxyIsJSONRPCResponse(row.body) == row.expected)
    }
}

@Suite("Dispatch JSON-RPC")
struct DispatchJSONRPCTests {

    @Test(arguments: dispatchJSONRPCRows)
    func dispatchJSONRPCAnswersEnvelope(row: DispatchJSONRPCRow) async {
        let handler = RecordingHandler()
        let response = await dispatchJSONRPC(Data(row.body.utf8), handler: handler)
        switch row.expected {
        case .exact(let expected):
            #expect(response == expected)
        case .failurePrefix(let code, let prefix):
            #expect(response?.id == .null)
            guard case .error(let error)? = response?.payload else {
                Issue.record("expected an error payload, got \(String(describing: response))")
                return
            }
            #expect(error.code == code)
            #expect(error.message.hasPrefix(prefix))
        }
        #expect(await handler.received.count == row.handled)
    }
}
