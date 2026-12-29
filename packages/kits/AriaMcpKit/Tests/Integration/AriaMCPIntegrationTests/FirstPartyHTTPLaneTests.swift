// Integration tests of the first-party authenticated lane over real loopback sockets,
// so the suite runs in the integration group. Its raw-reader timing tests are in
// Tests/Validation/AriaMCPValidationTests/HTTPRawReaderTimingTests.swift. This file holds
// the suite declaration; its test doubles and harness are in FirstPartyHTTPLaneTests+Support.swift.

import Testing
@testable import AriaMCP

// MARK: - First-party authenticated lane, end to end
//
// The protocol and server suites test the algebra and the middleware in
// isolation. This one drives real sockets: the whole point is to prove that
// what arrives on the wire is what gets authenticated, and that an
// unauthenticated peer cannot reach the JSON parser or the dispatcher.

@Suite("HTTP transport — first-party authenticated lane", .serialized, .scratchDirectory)
struct FirstPartyHTTPLaneTests {

    typealias Vectors = FirstPartyServerFixtures
    typealias ServerFixtures = FirstPartyServerFixtures
}
