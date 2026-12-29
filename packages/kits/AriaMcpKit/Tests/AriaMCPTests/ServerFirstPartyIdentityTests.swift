// ServerFirstPartyIdentityTests.swift: the first-party serverInfo reported on initialize.
import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import AriaMCP
import AriaMCPTestSupport
import ServingLib
import SubstrateKernel

// MARK: - Truthful first-party serverInfo
//
// `DaemonReadiness.handshakeAgrees` requires five values to match the verified
// descriptor, two of which — instance and estate identifiers — the authenticated
// lane reports in serverInfo. These cases pin both halves: that the
// authenticated lane reports them, and that the third-party lane's bytes carry
// no first-party field.

@Suite("Server dispatch — first-party identity", .serialized)
struct ServerFirstPartyIdentityTests {

    private func makeDispatcher() async throws -> ARIA_MCPDispatcher {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "aria-mcp-identity-tests")
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)
        )
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: pinnedCaptureInstant)
        let handle = try await kit.open(
            storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore()
        , now: pinnedCaptureInstant)
        let info = ARIA_MCPDispatcher.ServerInfo(name: "ARIA_MCP", version: "test")
        return ARIA_MCPDispatcher(info: info, tooling: ToolDispatcher(kit: kit, handle: handle))
    }

    private func initialize(_ dispatcher: ARIA_MCPDispatcher) async throws -> [String: JSONValue] {
        let request = JSONRPCRequest(
            jsonrpc: "2.0", id: .integer(1), method: "initialize",
            params: .object(["protocolVersion": .string("2025-11-25")])
        )
        let response = try #require(await dispatcher.handle(request))
        guard case .result(let value) = response.payload, let object = value.objectValue else {
            Issue.record("initialize did not return a result object")
            return [:]
        }
        return object
    }

    @Test("Without an identity the response is exactly what it was before this lane existed")
    func thirdPartyInitializeUnchanged() async throws {
        let result = try await initialize(try await makeDispatcher())
        let serverInfo = try #require(result["serverInfo"]?.objectValue)
        // Exactly two keys — no first-party field leaks onto the public lane.
        #expect(serverInfo.count == 2)
        #expect(serverInfo["name"]?.stringValue == "ARIA_MCP")
        #expect(serverInfo["version"]?.stringValue == "test")
        let capabilities = try #require(result["capabilities"]?.objectValue)
        #expect(capabilities["authenticated-first-party"] == nil)
        #expect(capabilities["tools"] != nil)
        #expect(capabilities["resources"] != nil)
        #expect(capabilities["prompts"] != nil)
        #expect(capabilities["logging"] != nil)
    }

    @Test("With a verified identity serverInfo reports every field readiness checks")
    func firstPartyInitializeIsTruthful() async throws {
        var descriptor = FirstPartyVectorFixture.vectorDescriptor(mac: [])
        descriptor.descriptorMAC = GrantHKDF.hmac(
            key: FirstPartyAuthProtocol.descriptorKey(installationRoot: FirstPartyVectorFixture.fixedRoot, profile: .mootx01),
            data: descriptor.macInput(profile: .mootx01)
        )
        let identity = FirstPartyServerIdentity(verifiedDescriptor: descriptor, serverName: "ARIA_MCP")
        let dispatcher = try await makeDispatcher().withFirstPartyIdentity(identity)
        let result = try await initialize(dispatcher)

        let serverInfo = try #require(result["serverInfo"]?.objectValue)
        // Every value is drawn from the same verified descriptor the client
        // checked, so a truthful serverInfo and a verified descriptor cannot
        // disagree.
        #expect(serverInfo["name"]?.stringValue == "ARIA_MCP")
        #expect(serverInfo["version"]?.stringValue == descriptor.binaryVersion)
        #expect(serverInfo["instanceIdentifier"]?.stringValue == descriptor.instanceIdentifier.uuidString)
        #expect(serverInfo["estateIdentifier"]?.stringValue == descriptor.estateIdentifier.uuidString)
        #expect(serverInfo["contractRevision"] == .integer(Int64(descriptor.contractRevision)))
        // Generations are decimal STRINGS: they are UInt64, and both Int64 and
        // JSON's safe-integer range are too small to carry them without either
        // trapping or losing exactness.
        #expect(serverInfo["descriptorGeneration"] == .string(String(descriptor.descriptorGeneration)))
        #expect(serverInfo["credentialGeneration"] == .string(String(descriptor.credentialGeneration)))
        #expect(serverInfo["mcpProtocolVersion"]?.stringValue == descriptor.mcpProtocolVersion)

        let capabilities = try #require(result["capabilities"]?.objectValue)
        #expect(capabilities["authenticated-first-party"] != nil)
        // The existing capabilities are additive, never displaced.
        #expect(capabilities["tools"] != nil)
        #expect(capabilities["resources"] != nil)
        #expect(capabilities["prompts"] != nil)
        #expect(capabilities["logging"] != nil)
    }

    @Test("Attaching an identity does not mutate the dispatcher it came from")
    func identityAttachmentIsNonMutating() async throws {
        var descriptor = FirstPartyVectorFixture.vectorDescriptor(mac: [])
        descriptor.descriptorMAC = GrantHKDF.hmac(
            key: FirstPartyAuthProtocol.descriptorKey(installationRoot: FirstPartyVectorFixture.fixedRoot, profile: .mootx01),
            data: descriptor.macInput(profile: .mootx01)
        )
        let base = try await makeDispatcher()
        let identity = FirstPartyServerIdentity(verifiedDescriptor: descriptor, serverName: "ARIA_MCP")
        _ = base.withFirstPartyIdentity(identity)
        // The original is a value type and must still be dark — otherwise
        // arming one lane would silently arm the other.
        #expect(base.firstPartyIdentity == nil)
        let serverInfo = try #require(try await initialize(base)["serverInfo"]?.objectValue)
        #expect(serverInfo.count == 2)
    }

    @Test("Generations above Int64.max are reported exactly, not trapped")
    func generationsAboveInt64MaxAreExact() async throws {
        // `Int64(someUInt64)` traps above Int64.max, and a monotonic counter has
        // no business being capped by a JSON encoder's signed range.
        var descriptor = FirstPartyVectorFixture.vectorDescriptor(mac: [])
        descriptor.credentialGeneration = UInt64.max
        descriptor.descriptorGeneration = UInt64(Int64.max) + 1
        descriptor.descriptorMAC = GrantHKDF.hmac(
            key: FirstPartyAuthProtocol.descriptorKey(installationRoot: FirstPartyVectorFixture.fixedRoot, profile: .mootx01),
            data: descriptor.macInput(profile: .mootx01)
        )
        let identity = FirstPartyServerIdentity(verifiedDescriptor: descriptor, serverName: "ARIA_MCP")
        let result = try await initialize(try await makeDispatcher().withFirstPartyIdentity(identity))
        let serverInfo = try #require(result["serverInfo"]?.objectValue)
        #expect(serverInfo["credentialGeneration"] == .string("18446744073709551615"))
        #expect(serverInfo["descriptorGeneration"] == .string("9223372036854775808"))
        // And the whole response still encodes.
        #expect((try? JSONValue.object(result).encoded()) != nil)
    }
}
