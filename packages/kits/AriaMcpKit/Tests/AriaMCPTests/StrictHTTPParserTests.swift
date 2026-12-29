// StrictHTTPParserTests.swift: the strict HTTP/1.1 request parser behind the first-party lane.
import Testing
import Foundation
import CryptoKit
@testable import AriaMCP
import AriaMCPTestSupport

// MARK: - Strict parser

@Suite("First-party auth server — strict request parsing")
struct StrictHTTPParserTests {

    static func raw(_ text: String) -> Data { Data(text.utf8) }

    @Test("A well-formed request parses and preserves duplicate headers in order")
    func parsesAndPreservesDuplicates() throws {
        let request = StrictHTTPParser.parse(Self.raw(
            "POST /mcp/first-party HTTP/1.1\r\n"
            + "Content-Type: application/json\r\n"
            + "Mootx01-Sequence: 1\r\n"
            + "Mootx01-Sequence: 2\r\n"
            + "Content-Length: 2\r\n"
            + "\r\n{}"
        ), maxBodyBytes: 4096)
        let parsed = try #require(request)
        #expect(parsed.method == "POST")
        #expect(parsed.requestTarget == "/mcp/first-party")
        // Both survive — which is the entire reason this parser exists.
        #expect(parsed.values(for: "mootx01-sequence") == ["1", "2"])
        // …and a duplicated header therefore has no single value.
        #expect(parsed.singleValue(for: "mootx01-sequence") == nil)
        #expect(parsed.body == Data("{}".utf8))
    }

    @Test("Field names are matched case-insensitively")
    func caseInsensitiveNames() {
        let parsed = StrictHTTPParser.parse(Self.raw(
            "POST /mcp/first-party HTTP/1.1\r\nCONTENT-TYPE: application/json\r\n\r\n"
        ), maxBodyBytes: 4096)
        #expect(parsed?.singleValue(for: "content-type") == "application/json")
    }

    @Test("Exactly the ASCII OWS the grammar allows is stripped, and nothing inside the value")
    func onlyASCIIWhitespaceStripped() {
        // Leading SP and trailing HTAB are the optional whitespace RFC 9110
        // permits around a field value, so stripping them is authorized. Spacing
        // INSIDE the value is part of the value and must survive — a parser that
        // collapsed it would change the bytes a MAC was computed over.
        let parsed = StrictHTTPParser.parse(Self.raw(
            "POST /mcp/first-party HTTP/1.1\r\nX-Test: \tvalue  with   spacing\t \r\n\r\n"
        ), maxBodyBytes: 4096)
        #expect(parsed?.singleValue(for: "x-test") == "value  with   spacing")
    }

    @Test("A non-ASCII byte anywhere in the header block refuses the whole request")
    func nonASCIIHeaderRefused() {
        // RFC 9110 deprecates obs-text in field values, and this lane has no use
        // for it. Refusing outright is stricter than decoding leniently, and it
        // removes the class of bug where two parsers disagree about how a
        // non-ASCII byte decodes — which for a MAC-bearing header means they
        // disagree about what was signed.
        #expect(StrictHTTPParser.parse(Self.raw(
            "POST /mcp/first-party HTTP/1.1\r\nX-Test: \u{00A0}value\r\n\r\n"
        ), maxBodyBytes: 4096) == nil)
    }

    @Test("Malformed requests are refused rather than normalized", arguments: [
        // Obsolete line folding.
        "POST /mcp/first-party HTTP/1.1\r\nContent-Type: application/\r\n json\r\n\r\n",
        // Bare LF is not a line ending in HTTP/1.1.
        "POST /mcp/first-party HTTP/1.1\nContent-Type: application/json\r\n\r\n",
        // Whitespace before the colon.
        "POST /mcp/first-party HTTP/1.1\r\nContent-Type : application/json\r\n\r\n",
        // Two spaces in the start line.
        "POST  /mcp/first-party HTTP/1.1\r\n\r\n",
        // Content-Length disagrees with the body — the smuggling primitive.
        "POST /mcp/first-party HTTP/1.1\r\nContent-Length: 99\r\n\r\n{}",
        // Non-canonical Content-Length.
        "POST /mcp/first-party HTTP/1.1\r\nContent-Length: 02\r\n\r\n{}",
        // Duplicate Content-Length.
        "POST /mcp/first-party HTTP/1.1\r\nContent-Length: 2\r\nContent-Length: 2\r\n\r\n{}",
        // Transfer-Encoding is the other half of request smuggling.
        "POST /mcp/first-party HTTP/1.1\r\nTransfer-Encoding: chunked\r\n\r\n",
        // A body with no Content-Length at all.
        "POST /mcp/first-party HTTP/1.1\r\n\r\n{}",
        // Empty field name.
        "POST /mcp/first-party HTTP/1.1\r\n: value\r\n\r\n",
        // No header terminator.
        "POST /mcp/first-party HTTP/1.1\r\n",
    ])
    func malformedRefused(text: String) {
        #expect(StrictHTTPParser.parse(Self.raw(text), maxBodyBytes: 4096) == nil)
    }

    @Test("A body larger than the cap is refused, never truncated")
    func oversizeBodyRefused() {
        let body = String(repeating: "a", count: 100)
        let text = "POST /mcp/first-party HTTP/1.1\r\nContent-Length: 100\r\n\r\n" + body
        #expect(StrictHTTPParser.parse(Self.raw(text), maxBodyBytes: 50) == nil)
    }

    // Splitting on CRLF alone leaves a bare LF (or a
    // bare CR) INSIDE a surviving header line, where a lenient downstream
    // parser would see a line break this parser did not — the classic
    // request-smuggling disagreement. Every byte of the header section must
    // therefore be free of bare line endings, not just the start line.
    @Test("Bare LF or bare CR anywhere in the header section refuses the whole request", arguments: [
        // Bare LF inside a header value — a lenient parser reads a forged
        // Authorization header where this parser read one field.
        "POST /mcp/first-party HTTP/1.1\r\nX-A: a\nAuthorization: forged\r\n\r\n",
        // LF-only ending between two header lines.
        "POST /mcp/first-party HTTP/1.1\r\nX-A: 1\nX-B: 2\r\n\r\n",
        // Bare CR inside a header value.
        "POST /mcp/first-party HTTP/1.1\r\nX-A: a\rb\r\n\r\n",
        // Bare LF as the final byte before the CRLFCRLF terminator.
        "POST /mcp/first-party HTTP/1.1\r\nX-A: ok\n\r\n\r\n",
        // Smuggled second Content-Length hidden behind a bare LF in a benign
        // header — the shape a front/back parser pair disagrees about.
        "POST /mcp/first-party HTTP/1.1\r\nX-Ignore: a\nContent-Length: 5\r\nContent-Length: 2\r\n\r\n{}",
    ])
    func bareLineEndingInHeaderRefused(text: String) {
        #expect(StrictHTTPParser.parse(Self.raw(text), maxBodyBytes: 4096) == nil)
    }

    @Test("A well-formed CRLF request parses identically when its bytes arrive fragmented")
    func fragmentedWellFormedRequestParses() {
        // TCP delivers bytes at arbitrary boundaries — including mid-CRLF.
        // Reassembly must be byte-transparent: the same bytes parse the same
        // way no matter how they were fragmented in transit.
        let fragments = [
            "POST /mcp/first-party HT", "TP/1.1\r", "\nContent-Type: application/json\r\n",
            "Content-Length: 2", "\r", "\n\r", "\n{}",
        ]
        var assembled = Data()
        for fragment in fragments { assembled.append(Data(fragment.utf8)) }
        let parsed = StrictHTTPParser.parse(assembled, maxBodyBytes: 4096)
        #expect(parsed?.singleValue(for: "content-type") == "application/json")
        #expect(parsed?.body == Data("{}".utf8))
    }
}
