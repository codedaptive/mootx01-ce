import Foundation
import Testing
@testable import AriaMCP

@Suite("First-party reviewer operation context")
struct FirstPartyProviderCallContextTrustedUserReviewerTests {
    private actor RecordingLedger: AriaV2MemoryUsageLedger {
        var surfaced = 0

        func recordSurfaced(_ memoryIDs: [UUID], estateID: UUID, callerID: String, at: Date) async {
            surfaced += 1
        }

        func recordDereferenced(_ memoryIDs: [UUID], estateID: UUID, callerID: String, at: Date) async {}
    }

    @Test func trustedSessionReviewsAsUserKeepingGrantAndLedger() async {
        let estateID = UUID(uuid: (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1))
        let identity = FirstPartyServerIdentity(
            name: "ARIA_MCP", binaryVersion: "test", instanceIdentifier: UUID(), estateIdentifier: estateID,
            descriptorGeneration: 1, credentialGeneration: 1, contractRevision: 2, mcpProtocolVersion: "2025-11-25")
        let request = FirstPartyAuthenticatedRequest(
            sessionIdentifier: Array(repeating: 7, count: 16), sequence: 1, body: Data(),
            restrictsRecallToExportable: false)
        let sessions = [
            FirstPartyProviderCallContext(ownerSessionIdentifier: Array(repeating: 7, count: 16),
                                          instanceIdentifier: identity.instanceIdentifier, estateIdentifier: estateID),
            FirstPartyProviderCallContext.managerSession(identity: identity),
            FirstPartyProviderCallContext(authenticated: request, identity: identity),
        ]
        let ledger = RecordingLedger()
        // The first-party executor sets no grant ID; a base that has one must keep it.
        let base = AriaV2MemoryOperationContext(
            estateID: estateID, callerID: "first-party:abc", serverIdentity: "srv",
            now: { Date(timeIntervalSince1970: 1234567890) }, maximumSensitivity: .restricted,
            exportableOnly: true, recallOrigin: .internal, usageLedger: ledger, grantCeiling: .secret,
            grantID: UUID(uuid: (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2)))

        for session in sessions {
            let result = session.reviewContext(base)
            #expect(result.callerID == "user")
            #expect(result.trustedUser == AriaV2TrustedUser())
            #expect(result.grantID?.uuidString == "00000000-0000-0000-0000-000000000002")
            await result.usageLedger.recordSurfaced([], estateID: estateID, callerID: "user", at: result.now())
        }
        #expect(await ledger.surfaced == 3)
    }

    @Test(arguments: [
        FirstPartyRecallPolicy(maximumSensitivity: .elevated, exportability: .exportableOnly),
        FirstPartyRecallPolicy(maximumSensitivity: .normal, exportability: .any),
    ], [false, true])
    func narrowedTrustedSessionKeepsItsCallerID(_ policy: FirstPartyRecallPolicy, owner: Bool) {
        let identity = FirstPartyServerIdentity(
            name: "ARIA_MCP", binaryVersion: "test", instanceIdentifier: UUID(), estateIdentifier: UUID(),
            descriptorGeneration: 1, credentialGeneration: 1, contractRevision: 2, mcpProtocolVersion: "2025-11-25")
        let session = owner
            ? FirstPartyProviderCallContext(ownerSessionIdentifier: Array(repeating: 7, count: 16),
                instanceIdentifier: identity.instanceIdentifier, estateIdentifier: identity.estateIdentifier)
            : FirstPartyProviderCallContext.managerSession(identity: identity)
        let base = AriaV2MemoryOperationContext(
            estateID: identity.estateIdentifier, callerID: "first-party:abc", serverIdentity: "srv")

        let result = session.withRecallPolicy(policy).reviewContext(base)
        #expect(result.callerID == "first-party:abc")
        #expect(result.trustedUser == nil)
    }

    @Test func untrustedSessionKeepsItsCallerID() {
        let identity = FirstPartyServerIdentity(
            name: "ARIA_MCP", binaryVersion: "test", instanceIdentifier: UUID(), estateIdentifier: UUID(),
            descriptorGeneration: 1, credentialGeneration: 1, contractRevision: 2, mcpProtocolVersion: "2025-11-25")
        let request = FirstPartyAuthenticatedRequest(
            sessionIdentifier: Array(repeating: 7, count: 16), sequence: 1, body: Data(),
            restrictsRecallToExportable: true)
        let session = FirstPartyProviderCallContext(authenticated: request, identity: identity)
        let base = AriaV2MemoryOperationContext(
            estateID: identity.estateIdentifier, callerID: "first-party:abc", serverIdentity: "srv")

        let result = session.reviewContext(base)
        #expect(result.callerID == "first-party:abc")
        #expect(result.trustedUser == nil)
    }
}
