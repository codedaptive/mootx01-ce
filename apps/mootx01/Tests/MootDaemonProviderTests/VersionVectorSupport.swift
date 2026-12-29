import Foundation
import Testing
import AriaMCP
@testable import MootDaemonProvider
import ServingLib

// MARK: - Test helpers

func schema3SealedPair(
    instance: UUID = UUID(uuidString: "CCCCCCCC-0000-0000-0000-000000000003")!,
    estate: UUID = UUID(uuidString: "AAAAAAAA-0000-0000-0000-000000000001")!,
    credentialGeneration: UInt64 = 1,
    descriptorGeneration: UInt64 = 1,
    capabilities: [String] = ["authenticated-first-party", "resident-estate", "tool-surface"],
    root: [UInt8] = [UInt8](repeating: 5, count: 32),
    vector: ProviderVersionVector = .current
) -> (descriptor: FirstPartyDescriptor, vector: ProviderVersionVector) {
    var descriptor = FirstPartyDescriptor(
        schemaVersion: FirstPartyAuthProtocol.descriptorSchemaVersion,
        providerIdentifier: ServingProfile.mootx01.providerIdentifier,
        serviceIdentifier: ServingProfile.mootx01.serviceIdentifier,
        endpoint: ServingProfile.mootx01.endpoint,
        authProtocol: FirstPartyAuthProtocol.authProtocolIdentifier,
        authKeyIdentifier: ServingProfile.mootx01.authKeyIdentifier,
        publishedAt: 1_700_000_000,
        instanceIdentifier: instance,
        estateIdentifier: estate,
        binaryVersion: "1.0.18",
        contractRevision: FirstPartyAuthProtocol.contractRevision,
        mcpProtocolVersion: FirstPartyAuthProtocol.mcpProtocolVersion,
        capabilities: capabilities.sorted(),
        credentialGeneration: credentialGeneration,
        descriptorGeneration: descriptorGeneration,
        descriptorMAC: []
    )
    descriptor.descriptorMAC = ProviderVersionVector.schema3MAC(
        descriptor: descriptor, vector: vector, installationRoot: root, profile: .mootx01
    )
    return (descriptor, vector)
}
