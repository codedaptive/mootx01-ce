import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import AriaMCP
import AriaMCPTestSupport
import ServingLib

/// Selected memory search admits the default estate only. A well-formed foreign
/// estate_id is a runner refusal; malformed UUIDs fail admission with -32602.
/// Registering another estate does not grant direct selected-surface access.
@Suite("Multi-estate routing", .serialized)
struct MultiEstateRoutingTests {
    private func openEstate(
        in kit: GeniusLocusKit, owner: OwnerCredentials
    ) async throws -> EstateHandle {
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: pinnedCaptureInstant)
        return try await kit.open(storage: storage, owner: owner,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), federate: true, now: pinnedCaptureInstant)
    }

    private func searchArgs(estateID: UUID? = nil) -> JSONValue {
        var args: [String: JSONValue] = ["query": .string("anything")]
        if let estateID { args["estate_id"] = .string(estateID.uuidString) }
        return .object(args)
    }

    /// Characterization of the selected gate, not the legacy resolveHandle path.
    @Test func selectedSearchRefusesUnknownAndRegisteredForeignEstates() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "mm-foreign")
        let selected = try await openEstate(in: kit, owner: owner)
        let foreign = try await openEstate(in: kit, owner: owner)
        let dispatcher = ToolDispatcher(kit: kit, handle: selected).registering(foreign)
        #expect(dispatcher.registeredEstates.contains { $0.estateUUID == foreign.estateUUID })
        for estateID in [UUID(), foreign.estateUUID] {
            let result = try await dispatcher.dispatch(
                name: "moot_memory_search", arguments: searchArgs(estateID: estateID))
            #expect(result.objectValue?["isError"] == .bool(true))
            #expect(result.objectValue?["structuredContent"]?.objectValue?["error"] == .object([
                "code": .string("invalid_argument"),
                "message": .string("The requested estate is not available to this caller."),
                "retryable": .bool(false),
            ]))
        }
    }

    @Test func selectedSearchMalformedEstateIDThrowsInvalidParams() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(in: kit, owner: .init(ownerIdentifier: "mm-malformed"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)
        await #expect {
            try await dispatcher.dispatch(name: "moot_memory_search", arguments: .object([
                "query": .string("anything"), "estate_id": .string("not-a-uuid"),
            ]))
        } throws: { error in
            (error as? JSONRPCError)?.code == -32602
        }
    }

    @Test func selectedSearchAcceptsDefaultAndImplicitEstate() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(in: kit, owner: .init(ownerIdentifier: "mm-default"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)
        for arguments in [searchArgs(), searchArgs(estateID: handle.estateUUID)] {
            let result = try await dispatcher.dispatch(name: "moot_memory_search", arguments: arguments)
            #expect(result.objectValue?["isError"] == .bool(false))
            let data = try #require(result.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue)
            #expect(data["results"] == .array([]))
        }
    }
}
