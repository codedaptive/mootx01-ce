import Foundation
import ServingLib
import Testing
@testable import AriaMCP

@Suite("First-party reviewer context minting")
struct FirstPartyProviderCallContextTrustedUserTests {
    @Test func restrictedSessionIsNotTrustedAndStaysUntrustedAfterNarrowing() {
        let identity = FirstPartyServerIdentity(name: "ARIA_MCP", binaryVersion: "test", instanceIdentifier: UUID(),
            estateIdentifier: UUID(), descriptorGeneration: 1, credentialGeneration: 1,
            contractRevision: 2, mcpProtocolVersion: "2025-11-25")
        let request = FirstPartyAuthenticatedRequest(
            sessionIdentifier: Array(repeating: 7, count: FirstPartyAuthProtocol.sessionIdentifierByteCount),
            sequence: 1, body: Data(), restrictsRecallToExportable: true)
        let context = FirstPartyProviderCallContext(authenticated: request, identity: identity)
        #expect(context.reviewsAsTrustedUser == false)
        #expect(context.withRecallPolicy(.noGrant).reviewsAsTrustedUser == false)
    }
}
