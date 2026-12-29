/// The two effective registries and their projected tool lists, built once.
///
/// The vault flag is the only key: it is the one environment input the
/// registry reads, and `descriptors` and everything `projectedTool()` reads
/// are constant (static values), so each variant is the same value on every call.
extension AriaV2SelectedCatalog {
    static let vaultOnRegistry = buildRegistry(vaultEnabled: true)
    static let vaultOffRegistry = buildRegistry(vaultEnabled: false)
    static let vaultOnProjectedTools = vaultOnRegistry.projectedTools
    static let vaultOffProjectedTools = vaultOffRegistry.projectedTools

    static func cachedRegistry(vaultEnabled: Bool) -> AriaV2EffectiveRegistry {
        vaultEnabled ? vaultOnRegistry : vaultOffRegistry
    }

    static func cachedProjectedTools(vaultEnabled: Bool) -> [ProjectedTool] {
        vaultEnabled ? vaultOnProjectedTools : vaultOffProjectedTools
    }

    private static func buildRegistry(vaultEnabled: Bool) -> AriaV2EffectiveRegistry {
        var capabilities: Set<AriaV2Capability> = [coreCapability]
        if vaultEnabled {
            capabilities.insert(vaultCapability)
        }
        return try! AriaV2EffectiveRegistry(
            descriptors: descriptors,
            inputs: .init(
                buildID: "aria-v2",
                lane: .public,
                capabilities: capabilities
            )
        )
    }
}
