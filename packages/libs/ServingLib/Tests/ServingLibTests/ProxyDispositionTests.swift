import Foundation
import Testing
import ServingLib

@Suite struct ProxyDispositionTests {
    struct Row: Sendable, CustomTestStringConvertible {
        let status: Int?
        let body: String
        let isRequest: Bool
        let expected: ProxyDisposition
        var testDescription: String {
            "\(status.map(String.init) ?? "nil") body=\(body) isRequest=\(isRequest)"
        }
    }

    static let ok = #"{"jsonrpc":"2.0","id":7,"result":{}}"#
    static let parseError = #"{"jsonrpc":"2.0","id":7,"error":{"code":-32700,"message":"Parse error"}}"#

    @Test(arguments: [
        Row(status: 202, body: "", isRequest: true, expected: .error("proxy: empty response (HTTP 202)")),
        Row(status: 202, body: ok, isRequest: true, expected: .relay),
        Row(status: 202, body: "", isRequest: false, expected: .silent),
        Row(status: 202, body: ok, isRequest: false, expected: .silent),
        Row(status: 200, body: ok, isRequest: true, expected: .relay),
        Row(status: 201, body: "boom", isRequest: true, expected: .relay),
        Row(status: 200, body: "", isRequest: true, expected: .error("proxy: empty response (HTTP 200)")),
        Row(status: 500, body: "", isRequest: true, expected: .error("proxy: empty response (HTTP 500)")),
        Row(status: 503, body: "", isRequest: true, expected: .error("proxy: empty response (HTTP 503)")),
        Row(status: 500, body: "boom", isRequest: true, expected: .error("proxy: HTTP 500")),
        Row(status: 503, body: "boom", isRequest: true, expected: .error("proxy: HTTP 503")),
        Row(status: 404, body: "boom", isRequest: true, expected: .error("proxy: HTTP 404")),
        Row(status: 500, body: parseError, isRequest: true, expected: .relay),
        Row(status: 400, body: ok, isRequest: true, expected: .relay),
        Row(status: 500, body: #"{"id":7}"#, isRequest: true, expected: .error("proxy: HTTP 500")),
        Row(status: 500, body: parseError, isRequest: false, expected: .error("proxy: HTTP 500")),
        Row(status: 0, body: parseError, isRequest: true, expected: .error("proxy: HTTP 0")),
        Row(status: 0, body: "", isRequest: true, expected: .error("proxy: empty response (HTTP 0)")),
        Row(status: 0, body: "boom", isRequest: true, expected: .error("proxy: HTTP 0")),
        Row(status: 300, body: "boom", isRequest: true, expected: .error("proxy: HTTP 300")),
        Row(status: nil, body: "boom", isRequest: true, expected: .error("proxy: non-HTTP response")),
        Row(status: nil, body: "", isRequest: true, expected: .error("proxy: non-HTTP response")),
    ])
    func proxyDispositionTable(row: Row) {
        #expect(proxyDisposition(statusCode: row.status, body: Data(row.body.utf8), isRequest: row.isRequest) == row.expected)
    }
}
