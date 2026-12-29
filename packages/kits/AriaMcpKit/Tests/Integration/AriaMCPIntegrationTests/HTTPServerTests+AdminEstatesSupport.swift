// HTTPServerTests helpers for the GET /api/admin/estates tests: the shared shape
// fixture, estates, dispatchers, a rostered server and the entry checks.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import AriaMCP

extension HTTPServerTests {

    /// The shared shape fixture `Tests/Conformance/aria_admin_estates_shape.json`,
    /// loaded relative to this source file as the conformance suites in
    /// AriaMCPTests load their vectors.
    func adminEstatesShape() throws -> [String: Any] {
        let url = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .appendingPathComponent("../../Conformance/aria_admin_estates_shape.json")
            .standardizedFileURL
        let data = try Data(contentsOf: url)
        return try #require(try JSONSerialization.jsonObject(with: data) as? [String: Any])
    }

    /// The fixture's vocabularies as sets, plus the words a closed rostered
    /// estate reports for backend and mountState.
    struct AdminEstatesVocabulary {
        let entryKeys: Set<String>
        let backends: Set<String>
        let mountStates: Set<String>
        let dutyStates: Set<String>
        let closedBackend: String
        let closedMountState: String

        init(shape: [String: Any]) throws {
            entryKeys = Set(try #require(shape["entryKeys"] as? [String]))
            backends = Set(try #require(shape["backends"] as? [String]))
            mountStates = Set(try #require(shape["mountStates"] as? [String]))
            dutyStates = Set(try #require(shape["dutyStates"] as? [String]))
            let closed = try #require(shape["closedEntry"] as? [String: String])
            closedBackend = try #require(closed["backend"])
            closedMountState = try #require(closed["mountState"])
        }
    }

    /// A duty state the test moves between two requests. The roster closure runs
    /// on the server's task, so reads and writes go through a lock.
    final class DutyStateCell: @unchecked Sendable {
        private let lock = NSLock()
        private var state: EstateDutyState

        init(_ state: EstateDutyState) { self.state = state }

        var current: EstateDutyState { lock.withLock { state } }

        func set(_ next: EstateDutyState) { lock.withLock { state = next } }
    }

    /// Open one more in-memory estate on `kit`, without registering or rostering
    /// it. The estate's identity is the manifest's estate UUID, not the
    /// configuration ID, so tests read UUIDs back from the returned handle.
    func openAdminEstate(on kit: GeniusLocusKit) async throws -> EstateHandle {
        let owner = OwnerCredentials(ownerIdentifier: "aria-mcp-http-admin-estates")
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)
        )
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Date(timeIntervalSince1970: 1_700_000_000))
        return try await kit.open(
            storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: Date(timeIntervalSince1970: 1_700_000_000)
        )
    }

    /// A dispatcher whose default estate is `handle`, with each of `extras` added
    /// through `ToolDispatcher.registering(_:)`.
    func adminEstatesDispatcher(
        kit: GeniusLocusKit,
        handle: EstateHandle,
        registering extras: [EstateHandle] = []
    ) -> ARIA_MCPDispatcher {
        let tooling = extras.reduce(ToolDispatcher(kit: kit, handle: handle)) { $0.registering($1) }
        let info = ARIA_MCPDispatcher.ServerInfo(name: "ARIA_MCP", version: "test")
        return ARIA_MCPDispatcher(info: info, tooling: tooling)
    }

    /// Serve `dispatcher` with `estateHosts` as its host roster on an OS-assigned
    /// loopback port. Enters through `HTTPServer.serve(withFD:)`, the instance
    /// entry point, so the roster is read from the server rather than passed per
    /// call. Calling the returned `stop` cancels the task, which closes the listener.
    func startServingHosted(
        _ dispatcher: ARIA_MCPDispatcher,
        estateHosts: [EstateHostStatus]
    ) throws -> (port: UInt16, stop: () -> Void) {
        let server = HTTPServer(dispatcher: dispatcher, port: 0, estateHosts: estateHosts)
        let (listenFD, port) = try server.bind()
        let task = Task { await server.serve(withFD: listenFD) }
        return (port, { task.cancel() })
    }

    /// GET /api/admin/estates over the loopback transport. The body must carry
    /// exactly one key, `hosted`. Entries come back in the order the server wrote them.
    func adminEstates(port: UInt16) throws -> [[String: Any]] {
        let result = try #require(httpRequest(port: port, method: "GET", body: "", path: "/api/admin/estates"))
        #expect(result.status == 200)
        let json = try #require(try JSONSerialization.jsonObject(with: result.body) as? [String: Any])
        #expect(Set(json.keys) == ["hosted"], "the body must carry exactly the key `hosted`; got \(Array(json.keys))")
        return try #require(json["hosted"] as? [[String: Any]])
    }

    /// One entry carries exactly the fixture's `entryKeys`, has `kind` GLK, and
    /// draws every value from the fixture vocabularies.
    func expectWellFormedAdminEntry(_ entry: [String: Any], _ vocab: AdminEstatesVocabulary) {
        #expect(Set(entry.keys) == vocab.entryKeys,
                "entry keys must be exactly \(vocab.entryKeys.sorted()); got \(Set(entry.keys).sorted())")
        #expect(entry["kind"] as? String == "GLK")
        #expect(vocab.backends.contains((entry["backend"] as? String) ?? ""),
                "backend \(String(describing: entry["backend"])) is outside the fixture vocabulary")
        #expect(vocab.mountStates.contains((entry["mountState"] as? String) ?? ""),
                "mountState \(String(describing: entry["mountState"])) is outside the fixture vocabulary")
        #expect(vocab.dutyStates.contains((entry["dutyState"] as? String) ?? ""),
                "dutyState \(String(describing: entry["dutyState"])) is outside the fixture vocabulary")
        #expect(UUID(uuidString: (entry["estateUUID"] as? String) ?? "") != nil)
    }
}
