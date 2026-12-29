@_spi(FirstPartyTestRoot) import AriaMCP
import Foundation
import Testing
import ServingLib
import SubstrateKernel

public func managerLaneTestAuthenticator(
    testRoot: [UInt8] = Array(repeating: 0x61, count: 32)
) throws -> FirstPartyAuthServer {
    let root = Array(repeating: UInt8(0x61), count: 32)
    var descriptor = FirstPartyDescriptor(
        schemaVersion: 2,
        providerIdentifier: ServingProfile.mootx01.providerIdentifier,
        serviceIdentifier: ServingProfile.mootx01.serviceIdentifier,
        endpoint: ServingProfile.mootx01.endpoint,
        authProtocol: FirstPartyAuthProtocol.authProtocolIdentifier,
        authKeyIdentifier: ServingProfile.mootx01.authKeyIdentifier,
        publishedAt: 1_766_000_000,
        instanceIdentifier: UUID(), estateIdentifier: UUID(), binaryVersion: "1.1.0",
        contractRevision: FirstPartyAuthProtocol.contractRevision,
        mcpProtocolVersion: FirstPartyAuthProtocol.mcpProtocolVersion,
        capabilities: [], credentialGeneration: 1, descriptorGeneration: 1, descriptorMAC: [])
    descriptor.descriptorMAC = GrantHKDF.hmac(
        key: FirstPartyAuthProtocol.descriptorKey(installationRoot: root, profile: .mootx01),
        data: descriptor.macInput(profile: .mootx01))
    try #require(descriptor.verifyMAC(installationRoot: root, profile: .mootx01), "satisfy the authenticator's verified-descriptor precondition")
    return FirstPartyAuthServer(
        testRoot: testRoot, credentialGeneration: 1, descriptor: descriptor,
        serverName: "resident-manager-lane-test", now: { 1_766_000_000 },
        randomBytes: { Array(repeating: 0x42, count: $0) })
}
