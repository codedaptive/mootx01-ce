import AriaMCPWire
import ServingLib

struct FirstPartyInitializeFields: MCPInitializeFieldSupplier {
    let identity: FirstPartyServerIdentity?
    let provider: (any FirstPartyProvider)?

    func serverInfoFields() -> [String: JSONValue] {
        guard let identity else { return [:] }
        var serverInfoFields: [String: JSONValue] = [
            "name": .string(identity.name),
            "version": .string(identity.binaryVersion),
            "instanceIdentifier": .string(identity.instanceIdentifier.uuidString),
            "estateIdentifier": .string(identity.estateIdentifier.uuidString),
            "descriptorGeneration": .string(String(identity.descriptorGeneration)),
            "credentialGeneration": .string(String(identity.credentialGeneration)),
            "contractRevision": .integer(Int64(identity.contractRevision)),
            "mcpProtocolVersion": .string(identity.mcpProtocolVersion),
        ]
        if provider != nil {
            serverInfoFields["first_party_provider"] = FirstPartyProviderCatalog.discovery.jsonValue
        }
        return serverInfoFields
    }

    func capabilityFields() -> [String: JSONValue] {
        guard identity != nil else { return [:] }
        return ["authenticated-first-party": .object([:])]
    }
}
