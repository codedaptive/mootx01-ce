import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import AriaMCP

/// The double-id requests, the reply check and the dispatcher that both halves
/// of `MCPNumberTokenConformanceTests` use: the stdio test in the unit target
/// and the HTTP test in the integration target. The dispatcher is also used by
/// `HTTPTransportSaturationTests` and `HTTPTransportHardeningTests`
/// (`+RoundTripCounters.swift`).
package enum MCPNumberTokenFixture {
    /// JSON-RPC ids that are doubles: the server echoes the id, so the reply
    /// carries a double written by the shipping writer.
    package static let doubleIDs = [("0.1", "0.10000000000000001"), ("1.0", "1"), ("1e-5", "1.0000000000000001e-05")]

    package static func ping(_ id: String) -> String { "{\"jsonrpc\":\"2.0\",\"id\":\(id),\"method\":\"ping\"}" }

    /// Whether `reply` carries `"id":<wire>` as a complete member.
    package static func carriesID(_ reply: String, _ wire: String) -> Bool {
        reply.contains("\"id\":\(wire),") || reply.contains("\"id\":\(wire)}")
    }

    package static func makeDispatcher() async throws -> ARIA_MCPDispatcher {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "aria-mcp-number-token-tests")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: pinnedCaptureInstant)
        let handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: pinnedCaptureInstant)
        return ARIA_MCPDispatcher(info: .init(name: "ARIA_MCP", version: "test"), tooling: ToolDispatcher(kit: kit, handle: handle))
    }
}
