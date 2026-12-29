// Sibling tests for FirstPartyProviderCallContext+NarrowedRecallPolicy.swift.
// Exercises the policy delivered to a single call.
import Foundation
import Testing
@testable import AriaMCP

@Suite struct FirstPartyProviderCallContextNarrowedRecallPolicyTests {
    private func identity() -> FirstPartyServerIdentity {
        FirstPartyServerIdentity(
            name: "ARIA_MCP", binaryVersion: "test", instanceIdentifier: UUID(), estateIdentifier: UUID(),
            descriptorGeneration: 1, credentialGeneration: 1, contractRevision: 2, mcpProtocolVersion: "2025-11-25")
    }

    @Test func managerWiderAuthorityDoesNotWidenPolicy() {
        let manager = FirstPartyProviderCallContext.managerSession(identity: identity())
        let authority = FirstPartyRecallPolicy(maximumSensitivity: .secret, exportability: .any)
        #expect(manager.narrowedRecallPolicy(by: authority) ==
                FirstPartyRecallPolicy(maximumSensitivity: .elevated, exportability: .any))
    }

    @Test func managerLowerSensitivityNarrowsPolicy() {
        let manager = FirstPartyProviderCallContext.managerSession(identity: identity())
        let authority = FirstPartyRecallPolicy(maximumSensitivity: .normal, exportability: .any)
        #expect(manager.narrowedRecallPolicy(by: authority) ==
                FirstPartyRecallPolicy(maximumSensitivity: .normal, exportability: .any))
    }

    @Test func managerExportableAuthorityNarrowsExportability() {
        let manager = FirstPartyProviderCallContext.managerSession(identity: identity())
        let authority = FirstPartyRecallPolicy(maximumSensitivity: .secret, exportability: .exportableOnly)
        #expect(manager.narrowedRecallPolicy(by: authority) ==
                FirstPartyRecallPolicy(maximumSensitivity: .elevated, exportability: .exportableOnly))
    }

    @Test func managerAuthorityNarrowsBothDimensions() {
        let manager = FirstPartyProviderCallContext.managerSession(identity: identity())
        let authority = FirstPartyRecallPolicy(maximumSensitivity: .normal, exportability: .exportableOnly)
        #expect(manager.narrowedRecallPolicy(by: authority) ==
                FirstPartyRecallPolicy(maximumSensitivity: .normal, exportability: .exportableOnly))
    }

    @Test func ownerTakesWiderAuthorityUnlikeManager() {
        let identity = identity()
        let owner = FirstPartyProviderCallContext(
            ownerSessionIdentifier: Array(repeating: 7, count: 16),
            instanceIdentifier: identity.instanceIdentifier, estateIdentifier: identity.estateIdentifier)
        let manager = FirstPartyProviderCallContext.managerSession(identity: identity)
        let authority = FirstPartyRecallPolicy(maximumSensitivity: .secret, exportability: .any)
        let ownerResult = owner.narrowedRecallPolicy(by: authority)
        #expect(ownerResult == owner.recallPolicy.restricted(by: authority))
        #expect(ownerResult == FirstPartyRecallPolicy(maximumSensitivity: .secret, exportability: .any))
        #expect(manager.narrowedRecallPolicy(by: authority) ==
                FirstPartyRecallPolicy(maximumSensitivity: .elevated, exportability: .any))
        #expect(ownerResult != manager.narrowedRecallPolicy(by: authority))
    }

    @Test func authenticatedExportableSessionUsesRestrictedPolicy() {
        let authenticated = FirstPartyAuthenticatedRequest(
            sessionIdentifier: Array(repeating: 7, count: 16), sequence: 1, body: Data(),
            restrictsRecallToExportable: true)
        let session = FirstPartyProviderCallContext(authenticated: authenticated, identity: identity())
        let authority = FirstPartyRecallPolicy(maximumSensitivity: .secret, exportability: .any)
        let result = session.narrowedRecallPolicy(by: authority)
        #expect(result == session.recallPolicy.restricted(by: authority))
        #expect(result == FirstPartyRecallPolicy(maximumSensitivity: .elevated, exportability: .exportableOnly))
    }
}
