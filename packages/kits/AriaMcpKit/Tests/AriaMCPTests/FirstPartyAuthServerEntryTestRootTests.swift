#if DEBUG
// The test-root initializer is available only in DEBUG builds.
import Testing
@_spi(FirstPartyTestRoot) import AriaMCP
import AriaMCPTestSupport

@Suite struct FirstPartyAuthServerEntryTestRootTests {
    @Test func testRootAuthenticatesClient() async throws {
        let root = FirstPartyVectorFixture.fixedRoot
        let descriptor = FirstPartyAuthServerTests.signedDescriptor()
        let server = FirstPartyAuthServer(
            testRoot: root, credentialGeneration: 1, descriptor: descriptor, serverName: "ARIA_MCP",
            now: { 1_766_000_000 }, randomBytes: { [UInt8](repeating: 0x5A, count: $0) }
        )
        let session = try await FirstPartyAuthServerTests.handshake(server, descriptor: descriptor)
        let request = firstPartySignedRequest(
            sessionIdentifier: session.sessionIdentifier, sessionKey: session.sessionKey, sequence: 1
        )
        let authenticated = try await server.authenticate(request)
        #expect(authenticated.sequence == 1)
        #expect(authenticated.sessionIdentifier == session.sessionIdentifier)
    }
}
#endif
