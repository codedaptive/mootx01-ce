// Opens the first-party reviewer fixture's manager lane through an auth server carrying its identity.

import Testing
@testable import AriaMCP

/// The fixture dispatcher's manager lane, opened through an auth server whose
/// descriptor carries the fixture's server identity.
func firstPartyManagerLane(_ fixture: FirstPartyReviewerFixture) async throws -> ARIA_MCPDispatcher {
    var descriptor = FirstPartyServerFixtures.vectorDescriptor()
    descriptor.instanceIdentifier = fixture.identity.instanceIdentifier
    descriptor.estateIdentifier = fixture.identity.estateIdentifier
    descriptor.binaryVersion = fixture.identity.binaryVersion
    descriptor.contractRevision = fixture.identity.contractRevision
    descriptor.mcpProtocolVersion = fixture.identity.mcpProtocolVersion
    descriptor.credentialGeneration = fixture.identity.credentialGeneration
    descriptor.descriptorGeneration = fixture.identity.descriptorGeneration
    let server = FirstPartyAuthServer(
        rootProvider: FixedFirstPartyRootProvider(root: FirstPartyServerFixtures.fixedRoot),
        descriptor: descriptor, serverName: fixture.identity.name, now: { 1_766_000_000 },
        randomBytes: { count in [UInt8](repeating: 7, count: count) })
    let identity = await server.identity
    let lane = fixture.dispatcher.managerLane(
        try await server.managerLaneCapability(), foregroundGate: fixture.session.kit.foregroundGate)
    #expect(identity == fixture.identity)
    #expect(lane.firstPartyIdentity == identity)
    return lane
}
