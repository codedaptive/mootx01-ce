// FirstPartyLaneSeparationTests.swift: the legacy and strict parsers stay separate, and the first-party lane's in-process pieces.
import Testing
import Foundation
import ServingLib
@testable import AriaMCP

// MARK: - Lane identity separation, public-parser equivalence, and the
// first-party lane's in-process pieces
//
// Guards against the AUTHENTICATED lane's machinery leaking into the
// UNAUTHENTICATED one, and pins the first-party pieces that need no listener:
// the read-socket owner, target matching and the hosted-estates method name.
// The tests here check the grammar at the parsers; the identity tests and the
// lane's socket tests (the raw reader's handshake body cap among them) are in
// FirstPartyLaneSeparationTests+Identity.swift and
// FirstPartyHTTPLaneTests+RawReaderBodyCap.swift (integration); the raw reader's timing tests
// are in HTTPRawReaderTimingTests.swift (validation).

@Suite("HTTP transport — lane separation under an armed first-party lane", .serialized)
struct FirstPartyLaneSeparationTests {

    @Test("An oversize Content-Length truncates rather than refusing, armed or not")
    func oversizeContentLengthTruncatesEitherWay() {
        // Exercised at the parser directly: driving a 4 MiB cap over a socket
        // would make this a throughput test rather than a semantics one.
        let body = #"{"jsonrpc":"2.0","id":1,"method":"ping"}"#
        let raw = Data(("POST / HTTP/1.1\r\nContent-Type: application/json\r\n"
                        + "Content-Length: 9999\r\n\r\n" + body).utf8)
        let legacy = HTTPServer.legacyCollapsedRequest(raw, maxBodyBytes: 16)
        // Legacy truncates at the cap and still yields a request.
        #expect(legacy != nil)
        #expect(legacy?.body.count == 16)
        // Strict refuses the same bytes, which is correct for the authenticated
        // lane and exactly why the two parsers cannot be shared.
        #expect(StrictHTTPParser.parse(raw, maxBodyBytes: 16) == nil)
    }

    @Test("The legacy view reproduces LoopbackHTTP's field handling")
    func legacyViewReproducesFieldHandling() throws {
        let raw = Data(("POST /x?y=1 HTTP/1.1\r\n"
                        + "Content-Type:   application/json  \r\n"
                        + "X-Dup: first\r\nX-Dup: second\r\n"
                        + "Content-Length: 2\r\n\r\n{}").utf8)
        let legacy = try #require(HTTPServer.legacyCollapsedRequest(raw, maxBodyBytes: 4096))
        #expect(legacy.method == "POST")
        #expect(legacy.path == "/x")
        #expect(legacy.query == "y=1")
        // Name lowercased; value trimmed of spaces.
        #expect(legacy.headers["content-type"] == "application/json")
        // Duplicates collapse last-wins.
        #expect(legacy.headers["x-dup"] == "second")
        #expect(legacy.body == Data("{}".utf8))
    }

    @Test("The raw-reader owner latches cancellation before registration")
    func rawReaderOwnerFailsClosedBeforeRegistration() {
        let owner = HTTPReadSocketOwner()
        owner.shutdownNow()
        #expect(owner.register(123) == false)
    }

    @Test("The hosted-estates method name is pinned to its wire string")
    func hostedEstatesMethodNameIsPinned() {
        #expect(ServingProfile.mootx01.hostedEstatesMethod == "mootx01/host/hosted-estates")
    }
}
