// Builds the first-party reviewer fixture: an in-memory estate with one proposed tunnel and its dispatcher.

import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import AriaMCP

func makeFirstPartyReviewerFixture(policy: FirstPartyRecallPolicy = .noGrant) async throws -> FirstPartyReviewerFixture {
    let kit = GeniusLocusKit()
    let owner = OwnerCredentials(ownerIdentifier: "trusted-reviewer-tests")
    let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
    _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Date(timeIntervalSince1970: 1_700_000_000))
    let handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: Date(timeIntervalSince1970: 1_700_000_000))
    func capture(_ subject: String) async throws -> Drawer {
        try await kit.capture(handle, CaptureFrame(
            content: subject, channel: .actuator, room: "review",
            latticeAnchor: LatticeAnchor(udcCode: "000", udcFacets: nil, wikidataQID: nil, wikidataQidsSecondary: nil),
            addedBy: "test", embeddingModelID: "default", sensitivity: .normal, kind: .prose,
            provenanceChannel: .mcpAgent, sourceType: .imported, eventTime: nil,
            exportability: .private_, subject: subject), now: Date())
    }
    let source = try await capture("source")
    let target = try await capture("target")
    let tunnel = try await kit.captureTunnel(handle, TunnelCaptureFrame(
        sourceWing: LocusKit.defaultWingName, sourceRoom: "review",
        targetWing: LocusKit.defaultWingName, targetRoom: "review",
        label: "review", addedBy: "test", sourceDrawerId: source.id, targetDrawerId: target.id,
        kind: .validates, originClass: .derived, lifecycle: .proposed), now: Date())
    let session = FirstPartyProviderEstateSession(kit: kit, handle: handle)
    let identity = FirstPartyServerIdentity(name: "ARIA_MCP", binaryVersion: "test", instanceIdentifier: UUID(),
        estateIdentifier: handle.estateUUID, descriptorGeneration: 1, credentialGeneration: 1,
        contractRevision: 2, mcpProtocolVersion: "2025-11-25")
    let provider = FirstPartyProviderExecutor()
    await provider.installFirstPartyProviderExecutorContext(ReviewerEstateContext(session: session))
    let dispatcher = ARIA_MCPDispatcher(info: .init(name: "ARIA_MCP", version: "1.1.0"),
        communityHandler: ReviewerNoCommunity(), firstPartyProvider: provider,
        firstPartyRecallPolicyAuthority: ConfigurableFirstPartyRecallPolicyAuthority(policy: policy))
    return FirstPartyReviewerFixture(session: session, identity: identity, dispatcher: dispatcher, tunnelID: tunnel.id)
}
