import Foundation
import ServingLib

extension FirstPartyAuthProtocolTests {

    static func descriptorVectors(_ inputs: ComputedVectorInputs) -> [String: Any] {
        let descriptor = inputs.descriptor
        return [
            "schemaVersion": descriptor.schemaVersion,
            "providerIdentifier": descriptor.providerIdentifier,
            "serviceIdentifier": descriptor.serviceIdentifier,
            "endpoint": descriptor.endpoint,
            "authProtocol": descriptor.authProtocol,
            "authKeyIdentifier": descriptor.authKeyIdentifier,
            "publishedAt": descriptor.publishedAt,
            "instanceIdentifier": descriptor.instanceIdentifier.uuidString,
            "estateIdentifier": descriptor.estateIdentifier.uuidString,
            "binaryVersion": descriptor.binaryVersion,
            "contractRevision": descriptor.contractRevision,
            "mcpProtocolVersion": descriptor.mcpProtocolVersion,
            "capabilities": descriptor.capabilities,
            "credentialGeneration": descriptor.credentialGeneration,
            "descriptorGeneration": descriptor.descriptorGeneration,
            "descriptorKeyHex": hex(inputs.descriptorKey),
            "macInputHex": hex(descriptor.macInput(profile: inputs.profile)),
            "descriptorMACHex": hex(descriptor.descriptorMAC),
            "canonicalBytesHex": hex(descriptor.canonicalBytes(profile: inputs.profile)),
            "digestHex": hex(inputs.digest),
        ]
    }
}
