import Testing
@testable import AriaMCP

@Suite("ARIA v2 selected catalog cache characterization")
struct AriaV2SelectedCatalogCacheTests {
    @Test func alternatingVaultProjectionMatchesIndependentRegistryProjection() throws {
        let off = ["MOOTX01_VAULT": "0"]
        let on: [String: String] = [:]
        let expectedOff = try independentRegistry(vault: false).projectedTools
        let expectedOn = try independentRegistry(vault: true).projectedTools

        for (environment, expected) in [(off, expectedOff), (on, expectedOn), (off, expectedOff), (on, expectedOn)] {
            #expect(ToolProjection.tools(environment: environment) == expected)
        }
    }

    @Test func alternatingVaultRegistriesMatchIndependentRegistries() throws {
        let off = ["MOOTX01_VAULT": "0"]
        let on: [String: String] = [:]
        let expectedOff = try independentRegistry(vault: false)
        let expectedOn = try independentRegistry(vault: true)

        for (environment, expected) in [(off, expectedOff), (on, expectedOn), (off, expectedOff), (on, expectedOn)] {
            #expect(AriaV2SelectedCatalog.registry(environment: environment) == expected)
        }
    }
}

private func independentRegistry(vault: Bool) throws -> AriaV2EffectiveRegistry {
    var capabilities: Set<AriaV2Capability> = [.init(rawValue: "core")]
    if vault {
        capabilities.insert(.init(rawValue: "vault"))
    }
    return try AriaV2EffectiveRegistry(
        descriptors: AriaV2SelectedCatalog.descriptors,
        inputs: .init(buildID: "aria-v2", lane: .public, capabilities: capabilities)
    )
}
