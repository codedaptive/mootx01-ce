import Foundation
import AriaMCP
import ServingLib

extension DaemonProvider {

    static func sealedDescriptor(
        configuration: DaemonProviderConfiguration,
        root: [UInt8],
        estate: EstateReadyProof,
        generations: ProviderGenerations,
        publishedAt: UInt64
    ) -> (FirstPartyDescriptor, ProviderVersionVector) {
        let vector = configuration.versionVector
        var descriptor = FirstPartyDescriptor(
            schemaVersion: FirstPartyAuthProtocol.descriptorSchemaVersion,
            providerIdentifier: ServingProfile.mootx01.providerIdentifier,
            serviceIdentifier: ServingProfile.mootx01.serviceIdentifier,
            endpoint: ServingProfile.mootx01.endpoint,
            authProtocol: FirstPartyAuthProtocol.authProtocolIdentifier,
            authKeyIdentifier: ServingProfile.mootx01.authKeyIdentifier,
            publishedAt: publishedAt,
            instanceIdentifier: configuration.instanceIdentifier,
            estateIdentifier: estate.estateIdentifier,
            binaryVersion: configuration.binaryVersion,
            contractRevision: FirstPartyAuthProtocol.contractRevision,
            mcpProtocolVersion: FirstPartyAuthProtocol.mcpProtocolVersion,
            capabilities: configuration.capabilities,
            credentialGeneration: generations.credential,
            descriptorGeneration: generations.descriptor,
            descriptorMAC: []
        )
        descriptor.descriptorMAC = ProviderVersionVector.schema3MAC(
            descriptor: descriptor, vector: vector, installationRoot: root, profile: .mootx01
        )
        return (descriptor, vector)
    }
}
