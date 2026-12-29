import AriaMCPWire

enum AriaV2SelectedCatalog {
    static let coreCapability = AriaV2Capability(rawValue: "core")
    static let vaultCapability = AriaV2Capability(rawValue: "vault")

    static func registry(environment: [String: String]) -> AriaV2EffectiveRegistry {
        cachedRegistry(vaultEnabled: ToolProjection.vaultEnabled(environment: environment))
    }

    static func capabilityDigest(environment: [String: String]) -> String {
        try! AriaV2CapabilityDigest.digest(registry: registry(environment: environment))
    }

    static var capabilityDigest: String {
        capabilityDigest(environment: [:])
    }

    static let descriptors = AriaCatalog.mcpLane.descriptors
}
