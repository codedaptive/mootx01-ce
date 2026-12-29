import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import AriaMCP
import AriaMCPTestSupport
import ServingLib

@Suite("Resolver estateID refusal text", .serialized)
struct ResolverEstateIDTextTests {
    private func makeHarness() async throws -> ToolDispatcher {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "resolver-estateid-text-tests")
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)
        )
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: pinnedCaptureInstant)
        let handle = try await kit.open(
            storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(),
            now: pinnedCaptureInstant)
        return ToolDispatcher(
            kit: kit, handle: handle, environment: ["MOOTX01_MEMORY_TOOL": "1"])
    }

    private func expectResolverRefusal(_ error: JSONRPCError, proof: String) {
        #expect(error.code == -32602, "\(proof): invalid params")
        #expect(
            error.message == "estateID must be a UUID string; omit it to use the default estate",
            "\(proof): exact resolver refusal text")
        #expect(error.data == nil, "\(proof): no error data")
    }

    // Twin of Rust wrong_typed_estate_id_uses_resolver_text.
    @Test(arguments: [JSONValue.integer(42), .bool(true), .object([:]), .array([]), .null])
    func wrongTypedEstateIDUsesResolverText(estateID: JSONValue) async throws {
        let dispatcher = try await makeHarness()
        let arguments: [String: JSONValue] = [
            "command": .string("view"),
            "path": .string("/memories"),
            "estateID": estateID,
        ]

        // Shipped dispatch proof: the enabled memory tool reaches resolveHandle.
        do {
            let reply = try await dispatcher.dispatch(name: "memory", arguments: .object(arguments))
            Issue.record("memory dispatch must throw a JSON-RPC refusal, not return \(reply)")
        } catch let error as JSONRPCError {
            expectResolverRefusal(error, proof: "shipped memory dispatch")
        }

        // Independent direct API proof, not additional shipped dispatch coverage.
        do {
            _ = try dispatcher.resolveHandle(arguments)
            Issue.record("direct resolveHandle must refuse a present non-string estateID")
        } catch let error as JSONRPCError {
            expectResolverRefusal(error, proof: "direct resolveHandle")
        }

        // resolveAnyRegistered has no current shipped caller; test its extraction directly.
        do {
            _ = try dispatcher.resolveAnyRegistered(arguments)
            Issue.record("direct resolveAnyRegistered must refuse a present non-string estateID")
        } catch let error as JSONRPCError {
            expectResolverRefusal(error, proof: "direct resolveAnyRegistered")
        }
    }
}
