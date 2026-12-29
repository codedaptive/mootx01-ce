import Foundation
import Testing
@testable import AriaMCP

@Suite("Legacy collapsed request head")
struct LegacyCollapsedRequestTests {
    @Test(arguments: [
        ("bare LF", "GET / HTTP/1.1\r\nX-A: one\nX-B: two\r\n\r\n", nil, nil, nil, nil as [String: String]?),
        ("bare CR", "GET / HTTP/1.1\r\nX-A: one\rX-B: two\r\n\r\n", nil, nil, nil, nil),
        ("bare LF in request line", "GET /\nHTTP/1.1\r\nX-A: v\r\n\r\n", nil, nil, nil, nil),
        ("bare CR in request line", "GET /\rHTTP/1.1\r\nX-A: v\r\n\r\n", nil, nil, nil, nil),
        ("obs-fold with colon", "GET / HTTP/1.1\r\n X-A: v\r\n\r\n", nil, nil, nil, nil),
        ("obs-fold without colon", "GET / HTTP/1.1\r\n\tcontinuation\r\n\r\n", nil, nil, nil, nil),
        ("empty name", "GET / HTTP/1.1\r\n: v\r\n\r\n", nil, nil, nil, nil),
        ("space before colon", "GET / HTTP/1.1\r\nX-A : v\r\n\r\n", nil, nil, nil, nil),
        ("tab before colon", "GET / HTTP/1.1\r\nX-A\t: v\r\n\r\n", nil, nil, nil, nil),
        ("at sign in name", "GET / HTTP/1.1\r\nX@A: v\r\n\r\n", nil, nil, nil, nil),
        ("parentheses in name", "GET / HTTP/1.1\r\nX(A): v\r\n\r\n", nil, nil, nil, nil),
        ("Kelvin sign in name", "GET / HTTP/1.1\r\nX\u{212A}: v\r\n\r\n", nil, nil, nil, nil),
        ("nonbreaking space in name", "GET / HTTP/1.1\r\n\u{00A0}X: v\r\n\r\n", nil, nil, nil, nil),
        ("ASCII fold and last wins", "GET / HTTP/1.1\r\nX-MiXeD: first\r\nx-mixed: second\r\n\r\n", "GET", "/", "", ["x-mixed": "second"]),
        ("nonbreaking spaces in value", "GET / HTTP/1.1\r\nX-A: \t\u{00A0}value\u{00A0}\t \r\n\r\n", "GET", "/", "", ["x-a": "\u{00A0}value\u{00A0}"]),
        ("combining mark after colon", "GET / HTTP/1.1\r\nX-A:\u{0301}value\r\n\r\n", "GET", "/", "", ["x-a": "\u{0301}value"]),
        ("combining mark after request space", "GET \u{0301}/path HTTP/1.1\r\n\r\n", "GET", "\u{0301}/path", "", [:]),
        ("combining mark after question mark", "GET /path?\u{0301}q HTTP/1.1\r\n\r\n", "GET", "/path", "\u{0301}q", [:]),
        ("skip colonless line", "GET / HTTP/1.1\r\nignored\r\nX-A: value\r\n\r\n", "GET", "/", "", ["x-a": "value"]),
        ("token punctuation", "GET / HTTP/1.1\r\nX!#$%&'*+-.^_`|~9: value\r\n\r\n", "GET", "/", "", ["x!#$%&'*+-.^_`|~9": "value"]),
    ])
    func legacyCollapsedRequestHead(testCase: (String, String, String?, String?, String?, [String: String]?)) throws {
        let (name, raw, method, path, query, headers) = testCase
        let request = HTTPServer.legacyCollapsedRequest(Data(raw.utf8), maxBodyBytes: 4096)
        guard let headers else {
            #expect(request == nil, "\(name) must be refused")
            return
        }
        let parsed = try #require(request, "\(name) must parse")
        #expect(parsed.method == method, "\(name)")
        #expect(parsed.path == path, "\(name)")
        #expect(parsed.query == query, "\(name)")
        #expect(parsed.headers == headers, "\(name)")
    }

    // Twin: Rust `header_value_trims_only_sp_and_htab`.
    @Test(arguments: [
        ("SP and HTAB", " \t", "localhost:4242", "http://localhost:4242", "text/event-stream"),
        ("NBSP", "\u{00A0}", "\u{00A0}localhost:4242\u{00A0}", "\u{00A0}http://localhost:4242\u{00A0}", "\u{00A0}text/event-stream\u{00A0}"),
        ("U+3000", "\u{3000}", "\u{3000}localhost:4242\u{3000}", "\u{3000}http://localhost:4242\u{3000}", "\u{3000}text/event-stream\u{3000}"),
        ("VT", "\u{000B}", "\u{000B}localhost:4242\u{000B}", "\u{000B}http://localhost:4242\u{000B}", "\u{000B}text/event-stream\u{000B}"),
        ("FF", "\u{000C}", "\u{000C}localhost:4242\u{000C}", "\u{000C}http://localhost:4242\u{000C}", "\u{000C}text/event-stream\u{000C}"),
    ])
    func headerValueTrimsOnlySPAndHTAB(testCase: (String, String, String, String, String)) throws {
        let (name, pad, host, origin, accept) = testCase
        let raw = "GET / HTTP/1.1\r\n"
            + "Host: \(pad)localhost:4242\(pad)\r\n"
            + "Origin: \(pad)http://localhost:4242\(pad)\r\n"
            + "Accept: \(pad)text/event-stream\(pad)\r\n\r\n"
        let parsed = try #require(HTTPServer.legacyCollapsedRequest(Data(raw.utf8), maxBodyBytes: 4096), "\(name) must parse")
        #expect(parsed.headers["host"] == host, "\(name)")
        #expect(parsed.headers["origin"] == origin, "\(name)")
        #expect(parsed.headers["accept"] == accept, "\(name)")
    }

    @Test(arguments: [
        ("differing Content-Length", "Content-Length: 999\r\nContent-Length: 40\r\n", nil, nil as String?),
        ("differing Content-Length in another case", "Content-Length: 999\r\ncOnTeNt-LeNgTh: 40\r\n", nil, nil),
        ("fullwidth digit Content-Length", "Content-Length: \u{FF14}\u{FF10}\r\n", nil, nil),
        ("Arabic-Indic digit Content-Length", "Content-Length: \u{0664}\u{0660}\r\n", nil, nil),
        ("ideographic space Content-Length", "Content-Length: \u{3000}40\r\n", nil, nil),
        ("Content-Length name case", "CONTENT-LENGTH: 7\r\n", 7, "abcd"),
        ("signed Content-Length", "Content-Length: +40\r\n", nil, nil),
        ("negative Content-Length", "Content-Length: -5\r\n", nil, nil),
        ("non-digit Content-Length", "Content-Length: abc\r\n", nil, nil),
        ("empty Content-Length", "Content-Length:\r\n", nil, nil),
        ("inner space Content-Length", "Content-Length: 4 0\r\n", nil, nil),
        ("list Content-Length", "Content-Length: 40, 40\r\n", nil, nil),
        ("nonbreaking space Content-Length", "Content-Length: \u{00A0}40\r\n", nil, nil),
        ("overflowing Content-Length", "Content-Length: 99999999999999999999\r\n", nil, nil),
        ("equal Content-Length repeated", "Content-Length: 40\r\ncOnTeNt-LeNgTh: 040\r\n", 40, "abcd"),
        ("Content-Length padded with SP and HTAB", "Content-Length:  \t4\t \r\n", 4, "abcd"),
        ("zero Content-Length", "Content-Length: 0\r\n", 0, ""),
        ("absent Content-Length", "", 0, ""),
    ])
    func legacyCollapsedRequestContentLength(testCase: (String, String, Int?, String?)) throws {
        let (name, headers, length, body) = testCase
        let raw = "POST / HTTP/1.1\r\n" + headers + "\r\nabcdef"
        let request = HTTPServer.legacyCollapsedRequest(Data(raw.utf8), maxBodyBytes: 4)
        guard let length, let body else {
            #expect(request == nil, "\(name) must be refused")
            return
        }
        let parsed = try #require(request, "\(name) must parse")
        #expect(parsed.contentLength == length, "\(name)")
        #expect(parsed.body == Data(body.utf8), "\(name)")
    }
}
