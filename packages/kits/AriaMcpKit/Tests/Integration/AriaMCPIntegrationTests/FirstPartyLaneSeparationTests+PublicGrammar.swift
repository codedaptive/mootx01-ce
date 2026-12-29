// FirstPartyLaneSeparationTests: the public lane's request grammar is the same armed
// or dark.

import Testing
import Foundation
@testable import AriaMCP

extension FirstPartyLaneSeparationTests {

    // MARK: The public grammar must not change when the lane is armed

    /// Every case the legacy parser ACCEPTS and the strict parser refuses.
    /// Routing the public lane through the strict parser would turn each of
    /// these into a 400 once a first-party authenticator was configured.
    static let legacyAcceptedRequests: [(name: String, raw: String)] = [
        ("equal Content-Length repeated",
         "POST / HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\n"
         + "Content-Length: 40\r\nContent-Length: 040\r\n\r\n"
         + #"{"jsonrpc":"2.0","id":1,"method":"ping"}"#),
        ("Transfer-Encoding present and ignored",
         "POST / HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\n"
         + "Transfer-Encoding: chunked\r\nContent-Length: 40\r\n\r\n"
         + #"{"jsonrpc":"2.0","id":1,"method":"ping"}"#),
        ("extra spaces in the request line",
         "POST  /  HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\n"
         + "Content-Length: 40\r\n\r\n" + #"{"jsonrpc":"2.0","id":1,"method":"ping"}"#),
        ("unknown HTTP version token",
         "POST / HTTP/1.9\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\n"
         + "Content-Length: 40\r\n\r\n" + #"{"jsonrpc":"2.0","id":1,"method":"ping"}"#),
    ]

    @Test(
        "A public request the legacy parser accepts behaves identically whether or not the lane is armed",
        arguments: legacyAcceptedRequests
    )
    func publicGrammarUnchangedWhenArmed(testCase: (name: String, raw: String)) async throws {
        // Dark.
        let (darkPort, stopDark) = try serve(try await makeDispatcher(), auth: nil)
        let dark = send(port: darkPort, raw: testCase.raw)
        stopDark()

        // Armed with a first-party authenticator.
        let auth = makeAuth(ServerFixtures.signedDescriptor())
        let (armedPort, stopArmed) = try serve(try await makeDispatcher(), auth: auth)
        let armed = send(port: armedPort, raw: testCase.raw)
        stopArmed()

        let darkStatus = dark?.components(separatedBy: "\r\n").first ?? "<none>"
        let armedStatus = armed?.components(separatedBy: "\r\n").first ?? "<none>"
        #expect(darkStatus == armedStatus, "\(testCase.name): status diverged when the lane was armed")
        // And the dark baseline must actually have been served, or the
        // comparison would be two identical failures agreeing with each other.
        #expect(darkStatus.contains("200"), "\(testCase.name): legacy parser must accept this")
        #expect(armed?.contains("\"result\"") == true, "\(testCase.name): must still dispatch")
    }

    static let bothRefuseRequests: [(name: String, header: String, hasContentLength: Bool)] = [
        ("space before colon", "X-Test : value", false),
        ("tab before colon", "X-Test\t: value", false),
        ("obs-fold", " X-Test: value", false),
        ("empty name", ": value", false),
        ("non-token name", "X@A: value", false),
        ("bare LF", "X-Test: one\nX-Other: two", false),
        ("bare CR", "X-Test: one\rX-Other: two", false),
        ("differing Content-Length", "Content-Length: 999\r\nContent-Length: 40", true),
        ("differing Content-Length in another case", "Content-Length: 999\r\ncOnTeNt-LeNgTh: 40", true),
        ("fullwidth digit Content-Length", "Content-Length: \u{FF14}\u{FF10}", true),
        ("Arabic-Indic digit Content-Length", "Content-Length: \u{0664}\u{0660}", true),
        ("ideographic space Content-Length", "Content-Length: \u{3000}40", true),
        ("signed Content-Length", "Content-Length: +40", true),
        ("negative Content-Length", "Content-Length: -5", true),
        ("non-digit Content-Length", "Content-Length: abc", true),
        ("empty Content-Length", "Content-Length:", true),
        ("inner space Content-Length", "Content-Length: 4 0", true),
        ("list Content-Length", "Content-Length: 40, 40", true),
        ("nonbreaking space Content-Length", "Content-Length: \u{00A0}40", true),
        ("overflowing Content-Length", "Content-Length: 99999999999999999999", true),
    ]

    @Test("Malformed public heads are refused when dark and armed", arguments: bothRefuseRequests)
    func publicMalformedHeadRefusedEitherWay(testCase: (name: String, header: String, hasContentLength: Bool)) async throws {
        let raw = "POST / HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\n"
            + testCase.header + "\r\n" + (testCase.hasContentLength ? "" : "Content-Length: 40\r\n") + "\r\n"
            + #"{"jsonrpc":"2.0","id":1,"method":"ping"}"#
        let (darkPort, stopDark) = try serve(try await makeDispatcher(), auth: nil)
        let dark = send(port: darkPort, raw: raw)
        stopDark()

        let auth = makeAuth(ServerFixtures.signedDescriptor())
        let (armedPort, stopArmed) = try serve(try await makeDispatcher(), auth: auth)
        let armed = send(port: armedPort, raw: raw)
        stopArmed()

        let darkResponse = try #require(dark, "\(testCase.name): dark connection or send failed")
        let armedResponse = try #require(armed, "\(testCase.name): armed connection or send failed")
        #expect(darkResponse.isEmpty, "\(testCase.name): dark must close silently")
        #expect(armedResponse.isEmpty, "\(testCase.name): armed must close silently")
    }

    @Test("A body sent without Content-Length is discarded on the public lane, armed or not")
    func bodyWithoutContentLengthDiscardedEitherWay() async throws {
        // The legacy parser drops the body entirely, so this is a JSON parse
        // error at the JSON-RPC layer — HTTP 200 with a JSON-RPC error — not a
        // transport-level 400.
        let raw = "POST / HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\n\r\n"
            + #"{"jsonrpc":"2.0","id":1,"method":"ping"}"#

        let (darkPort, stopDark) = try serve(try await makeDispatcher(), auth: nil)
        let dark = send(port: darkPort, raw: raw)
        stopDark()

        let auth = makeAuth(ServerFixtures.signedDescriptor())
        let (armedPort, stopArmed) = try serve(try await makeDispatcher(), auth: auth)
        let armed = send(port: armedPort, raw: raw)
        stopArmed()

        // Guard before comparing: two nil or two empty responses pass every optional
        // comparison without proving anything.  Require that both sides are non-nil
        // and contain an HTTP response line before comparing them to each other.
        let darkResponse = try #require(dark, "the dark lane produced no response at all")
        let armedResponse = try #require(armed, "the armed lane produced no response at all")
        try #require(darkResponse.contains("HTTP/1.1"),
                     "the dark lane response is not an HTTP response: \(darkResponse.debugDescription)")
        try #require(armedResponse.contains("HTTP/1.1"),
                     "the armed lane response is not an HTTP response: \(armedResponse.debugDescription)")
        // Now compare as non-optional Strings; nil/empty would have been caught above.
        #expect(darkResponse.components(separatedBy: "\r\n").first == armedResponse.components(separatedBy: "\r\n").first)
        #expect(darkResponse.contains("Parse error") == armedResponse.contains("Parse error"))
    }
}
