import Foundation
import ServingLib
import Testing
@testable import AriaMCP

@Suite("FirstPartyProvider contract")
struct FirstPartyProviderCatalogTests {
    @Test func fixedCatalogAndDiscoveryMatchSharedVectors() throws {
        let fixture = try fixtureObject()
        let provider = try #require(fixture["provider"]?.objectValue)

        #expect(provider["provider"] == .string(FirstPartyProviderCatalog.providerName))
        #expect(provider["contract_version"] == .string(FirstPartyProviderCatalog.contractVersion))
        #expect(provider["aria_supported_version"] == .string(FirstPartyProviderCatalog.supportedARIAVersion))
        #expect(provider["capabilities"] == .array(FirstPartyProviderCatalog.capabilities.map(JSONValue.string)))
        #expect(provider["capability_digest"] == .string(FirstPartyProviderCatalog.capabilityDigest))
        #expect(FirstPartyProviderCatalog.discovery.jsonValue == .object(provider))

        let operations = try #require(fixture["operations"]?.arrayValue)
        #expect(operations.count == 28)
        #expect(operations.count == FirstPartyProviderCatalog.registry.operations.count)
        for vector in operations {
            let operation = try #require(vector.objectValue)
            let name = try #require(operation["name"]?.stringValue)
            let descriptor = try #require(FirstPartyProviderCatalog.registry.operation(named: name))
            #expect(descriptor.identity.rawValue == operation["identity"]?.stringValue)
            #expect(descriptor.effect.rawValue == operation["effect"]?.stringValue)
            let meta = try #require(descriptor.projection.outputSchema.objectValue?["properties"]?.objectValue?["meta"]?.objectValue)
            let metaProperties = try #require(meta["properties"]?.objectValue)
            #expect(metaProperties["effect"]?.objectValue?["const"] == .string(descriptor.effect.rawValue))
            #expect(metaProperties["completeness"] == nil)
        }
    }

    @Test func contractDoesNotFollowPublicCatalogSelection() throws {
        let stableNames = FirstPartyProviderCatalog.registry.operations.map(\.publicName)
        let stableSchemas = FirstPartyProviderCatalog.registry.operations.map(\.inputSchema)
        let stableDigest = FirstPartyProviderCatalog.capabilityDigest
        let publicTools = ToolProjection.tools(environment: [:])

        let publicEnabled = AriaV2SelectedCatalog.capabilityDigest(environment: [:])
        let publicWithoutVault = AriaV2SelectedCatalog.capabilityDigest(environment: ["MOOTX01_VAULT": "0"])
        #expect(publicTools.count == 93)
        #expect(publicEnabled == "2daa6c70cdd6468a0bdd67abcea78b88686bf4b721ad9e261d869ebb919b4627")
        #expect(stableNames.count == 28)
        #expect(stableDigest == "071b40ea4ca8c4f2df722d102e41ee643bc6c26a3bcdbb2b0a326a42f17c4e47")
        #expect(publicEnabled != stableDigest)
        #expect(publicEnabled != publicWithoutVault)
        #expect(FirstPartyProviderCatalog.registry.operations.map(\.publicName) == stableNames)
        #expect(FirstPartyProviderCatalog.registry.operations.map(\.inputSchema) == stableSchemas)
        #expect(FirstPartyProviderCatalog.capabilityDigest == stableDigest)

        let names = Set(stableNames)
        #expect(!names.contains("moot_dream"))
        #expect(publicTools.map(\.name).contains("moot_dream"))
        #expect(names.isDisjoint(with: ["moot_file_packet", "moot_packet_get", "moot_vault_export"]))
        #expect(!names.contains { $0.hasPrefix("moot_community_") })
    }

    @Test func vectorsKeepMCPToolsListAndToolsCallEnvelopes() throws {
        let fixture = try fixtureObject()
        let examples = try #require(fixture["jsonrpc_examples"]?.arrayValue)
        let expectedMethods = ["tools/list", "tools/call", "tools/call"]

        for (example, expectedMethod) in zip(examples, expectedMethods) {
            let request = try #require(JSONRPCRequest.decode(example))
            #expect(request.jsonrpc == "2.0")
            #expect(request.method == expectedMethod)
        }

        let operations = try #require(fixture["operations"]?.arrayValue)
        for operation in operations {
            let vector = try #require(operation.objectValue)
            let name = try #require(vector["name"]?.stringValue)
            let arguments = try #require(vector["arguments"]?.objectValue)
            try FirstPartyProviderCatalog.validateArguments(name: name, arguments: arguments)
            #expect(FirstPartyProviderCatalog.registry.operation(named: name) != nil)
            #expect(arguments["estate_id"] == nil)
        }

        for example in examples.dropFirst() {
            let request = try #require(JSONRPCRequest.decode(example))
            let params = try #require(request.params?.objectValue)
            let name = try #require(params["name"]?.stringValue)
            let arguments = try #require(params["arguments"]?.objectValue)
            try FirstPartyProviderCatalog.validateArguments(name: name, arguments: arguments)
            #expect(FirstPartyProviderCatalog.registry.operation(named: name) != nil)
        }
    }

    private func fixtureObject() throws -> [String: JSONValue] {
        let url = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .appendingPathComponent("Conformance/first_party_provider_v1_vectors.json")
        return try #require(JSONValue.parse(Data(contentsOf: url)).objectValue)
    }
}
