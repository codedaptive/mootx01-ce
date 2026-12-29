import Foundation
import Security
import Testing
@testable import AriaMCP
import AriaMCPTestSupport

@Suite struct FirstPartyAuthServerEntryKeychainTests {
    @Test func keychainRootAuthenticatesClient() async throws {
        let root = FirstPartyVectorFixture.fixedRoot
        let descriptor = FirstPartyAuthServerTests.signedDescriptor()
        let provider = DataProtectionKeychainRootProvider(
            accessGroup: "G94X5T5GK7.com.codedaptive.mootx01.shared",
            credentialGeneration: 1,
            lookup: { _ in (errSecSuccess, Data(root)) }
        )
        let server = FirstPartyAuthServer(
            keychainRoot: provider, descriptor: descriptor, serverName: "ARIA_MCP",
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
