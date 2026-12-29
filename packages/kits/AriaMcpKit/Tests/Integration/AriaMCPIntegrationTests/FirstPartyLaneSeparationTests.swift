// Integration tests that the armed first-party lane leaks neither identity nor grammar
// into the public lane, over real loopback sockets. The suite's parser-level unit tests
// are in Tests/AriaMCPTests/FirstPartyLaneSeparationTests.swift. The harness is in
// FirstPartyLaneSeparationTests+Support.swift.

import Testing

// MARK: - Lane identity separation, and public-parser equivalence
//
// Guards against the AUTHENTICATED lane's machinery leaking into the
// UNAUTHENTICATED one — first the identity, then the grammar. These tests catch
// either leak.

@Suite("HTTP transport — lane separation under an armed first-party lane", .serialized)
struct FirstPartyLaneSeparationTests {

    typealias Vectors = FirstPartyServerFixtures
    typealias ServerFixtures = FirstPartyServerFixtures
}
