// RecallShapedRoomTests — `moot_recall_shaped`'s optional `room` argument.
//
// A room name narrows the recall to that room of `wing`. Room names repeat
// across wings, so `room` without `wing` is refused. The fixture puts the
// query's words in two rooms of one wing and in a same-named room of another
// wing, and links an in-room hit to an other-room drawer by a `responds_to`
// tunnel, so the lexical (BM25), dense and graph lanes each have an
// other-room drawer to propose. The wing-only recall shows each lane does
// propose one; the room-scoped call must return only the room's drawers.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
import AriaMCPTestSupport
import ServingLib
@testable import AriaMCP

/// A fresh storage did not classify as new, so there is no token to create its
/// estate's current layout with.
private struct NotANewEstateDatabase: Error {
    let state: EstateDatabaseState
}

@Suite("moot_recall_shaped room argument", .serialized)
struct RecallShapedRoomTests {

    private struct Fixture {
        let dispatcher: ToolDispatcher
        let kit: GeniusLocusKit
        let handle: EstateHandle
        /// Drawer id by fixture name.
        let ids: [String: String]
    }

    /// The other-room drawers the lanes can reach: `betaLexical` shares the
    /// query's words (lexical and dense lanes), `betaTunnel` shares none and
    /// is reached only through the `responds_to` tunnel from `alphaHead`;
    /// `archiveAlpha` sits in a room named `alpha` of another wing.
    private static let notInRoom: Set<String> = ["betaLexical", "betaTunnel", "archiveAlpha"]

    private func makeFixture() async throws -> Fixture {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "recall-shaped-room-tests")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let state = try await EstateDatabaseClassifier.classify(storage: storage)
        guard case .new(let newDatabase) = state else { throw NotANewEstateDatabase(state: state) }
        let handle = try await kit.provision(
            newDatabase: newDatabase, storage: storage, owner: owner,
            params: EstateProvisionParams(
                estateName: "Recall Shaped Room Test Estate", kind: .glk, zoomWindowLow: 1, zoomWindowHigh: 10,
                frameworkProfile: "KnowledgeWork", syncMode: .none, lifetime: .ephemeral),
            embeddingModels: [.deterministic], now: pinnedCaptureInstant)
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)
        let records: [(name: String, wing: String, room: String, content: String)] = [
            ("alphaHead", "Projects", "alpha", "heron migration counts along the alpha marsh survey"),
            ("alphaSecond", "Projects", "alpha", "heron nesting survey notes from the alpha marsh"),
            ("betaLexical", "Projects", "beta", "heron migration counts along the beta marsh survey"),
            ("betaTunnel", "Projects", "beta", "quarterly invoice ledger totals reconciled"),
            ("archiveAlpha", "Archive", "alpha", "heron migration counts along the archive marsh survey"),
        ]
        var ids: [String: String] = [:]
        for r in records {
            let result = try await dispatcher.dispatch(name: "moot_file_memory", arguments: .object([
                "content": .string(r.content), "subject": .string(r.content),
                "wing": .string(r.wing), "location": .string(r.room),
                // Index before returning, so every lane sees the drawer at once.
                "impatient": .bool(true),
            ]))
            ids[r.name] = try #require(Self.filedID(result), "moot_file_memory returned no id: \(result)")
        }
        let link = try await dispatcher.dispatch(name: "moot_link_memories", arguments: .object([
            "from_id": .string(ids["alphaHead"]!), "to_id": .string(ids["betaTunnel"]!),
            "relationship": .string("responds_to"),
        ]))
        #expect(link.objectValue?["isError"] == .bool(false), "moot_link_memories failed: \(link)")
        return Fixture(dispatcher: dispatcher, kit: kit, handle: handle, ids: ids)
    }

    /// The new drawer's id from a `moot_file_memory` reply: the structured
    /// payload's id, else the compact text's `filed memory <id>` line.
    private static func filedID(_ result: JSONValue) -> String? {
        let data = result.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue
        if let id = data?["id"]?.stringValue ?? data?["memory_id"]?.stringValue { return id.lowercased() }
        let line = result.objectValue?["content"]?.arrayValue?.first?.objectValue?["text"]?.stringValue?
            .split(separator: "\n").first.map(String.init) ?? ""
        guard line.hasPrefix("filed memory ") else { return nil }
        return String(line.dropFirst("filed memory ".count)).lowercased()
    }

    /// The ids `moot_recall_shaped` returned, in order.
    private static func returnedIDs(_ result: JSONValue) -> [String] {
        let rows = result.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["results"]?.arrayValue ?? []
        return rows.compactMap { $0.objectValue?["id"]?.stringValue?.lowercased() }
    }

    /// The balanced unionBest request `ShapedRecall` issues, over `filter`.
    private static func balanced(_ query: String, _ filter: LocusKit.Filter) -> GLKRecallRequest {
        GLKRecallRequest(
            frame: LocusKit.RecallFrame(filterChain: [filter], hydrationLevel: .full, limit: 20, ordering: .byEventTimeDesc),
            mode: .unionBest, scoring: .matrixAware, limit: 20, fallback: .allowDegraded,
            queryText: query, origin: .internal, door: "recall_shaped")
    }

    @Test("the schema advertises room as a string beside wing")
    func schemaAdvertisesRoom() throws {
        let tool = try #require(AriaV2SelectedCatalog.descriptors.first { $0.publicName == "moot_recall_shaped" })
        let props = try #require(tool.inputSchema.objectValue?["properties"]?.objectValue)
        #expect(props["room"] == .object(["type": .string("string")]))
        #expect(props["wing"] == .object(["type": .string("string")]))
    }

    @Test("room with wing is accepted; room without wing, and an empty room, are refused")
    func roomRequiresWing() throws {
        let accepted = try AriaV2RecallLensRequest(tool: "moot_recall_shaped", arguments: .object([
            "query": .string("heron"), "wing": .string("Projects"), "room": .string("alpha")]))
        #expect(accepted.arguments["room"] == .string("alpha"))
        do {
            _ = try AriaV2RecallLensRequest(tool: "moot_recall_shaped", arguments: .object([
                "query": .string("heron"), "room": .string("alpha")]))
            Issue.record("room without wing must be refused")
        } catch let error as JSONRPCError {
            #expect(error.code == JSONRPCErrorCode.invalidParams)
            #expect(error.data?.objectValue?["path"] == .string("$.room"))
            #expect(error.message == "Argument 'room' requires 'wing': room names repeat across wings.")
        }
        #expect(throws: JSONRPCError.self) {
            _ = try AriaV2RecallLensRequest(tool: "moot_recall_shaped", arguments: .object([
                "query": .string("heron"), "wing": .string("Projects"), "room": .string("  ")]))
        }
        // `room` belongs to moot_recall_shaped alone; the other recall verbs keep their roster.
        #expect(throws: JSONRPCError.self) {
            _ = try AriaV2RecallLensRequest(tool: "moot_recall_precise", arguments: .object([
                "query": .string("heron"), "wing": .string("Projects"), "room": .string("alpha")]))
        }
    }

    @Test("room without wing is refused on the dispatched call")
    func dispatchedRoomWithoutWingRefused() async throws {
        let fixture = try await makeFixture()
        defer { Task { try? await fixture.kit.close(fixture.handle) } }
        await #expect(throws: JSONRPCError.self) {
            _ = try await fixture.dispatcher.dispatch(name: "moot_recall_shaped", arguments: .object([
                "query": .string("heron migration counts"), "room": .string("alpha"), "filter": .string("unconfirmed")]))
        }
    }

    @Test("each lane proposes an other-room drawer under the wing alone, and none survives the room")
    func roomScopeHoldsForEveryLane() async throws {
        let fixture = try await makeFixture()
        defer { Task { try? await fixture.kit.close(fixture.handle) } }
        let query = "heron migration counts"
        let name = Dictionary(uniqueKeysWithValues: fixture.ids.map { ($1, $0) })

        // Witness: under the wing alone, the lexical, dense and graph lanes
        // each propose a beta drawer, so the room scope below has something
        // to hold back in every lane.
        let wingOnly = try await fixture.kit.recall(fixture.handle,
            Self.balanced(query, .all([.unconfirmed, .inWing("Projects")])), now: pinnedCaptureInstant)
        var laneReachedBeta: [RecallEvidencePath: Set<String>] = [:]
        for hit in wingOnly.hits where name[hit.id.lowercased()]?.hasPrefix("beta") == true {
            for source in hit.sources { laneReachedBeta[source, default: []].insert(name[hit.id.lowercased()]!) }
        }
        #expect(laneReachedBeta[.corpusBM25]?.contains("betaLexical") == true,
                "the BM25 lane must propose the beta lexical twin under the wing; lanes: \(laneReachedBeta)")
        #expect(laneReachedBeta[.vectorDense]?.isEmpty == false,
                "the dense lane must propose a beta drawer under the wing; lanes: \(laneReachedBeta)")
        #expect(laneReachedBeta[.locusGraph]?.contains("betaTunnel") == true,
                "the graph lane must reach the tunnel's beta far end under the wing; lanes: \(laneReachedBeta)")

        // The same recall with the room: no lane's hit is outside alpha.
        let roomed = try await fixture.kit.recall(fixture.handle,
            Self.balanced(query, .all([.unconfirmed, .inWing("Projects"), .inRoom("alpha")])), now: pinnedCaptureInstant)
        for hit in roomed.hits {
            #expect(!Self.notInRoom.contains(name[hit.id.lowercased()] ?? ""),
                    "\(name[hit.id.lowercased()] ?? hit.id) leaked through lanes \(hit.sources)")
        }

        // The ARIA call: balanced and the lane-steering presets return only
        // the alpha drawers of Projects, and do return them.
        for preset in ["balanced", "lexical", "not_lexical", "connection"] {
            let result = try await fixture.dispatcher.dispatch(name: "moot_recall_shaped", arguments: .object([
                "query": .string(query), "preset": .string(preset), "filter": .string("unconfirmed"),
                "wing": .string("Projects"), "room": .string("alpha"), "limit": .integer(10),
            ]))
            #expect(result.objectValue?["isError"] == .bool(false), "\(preset): \(result)")
            let returned = Self.returnedIDs(result).map { name[$0] ?? $0 }
            #expect(Set(returned).isSubset(of: ["alphaHead", "alphaSecond"]), "\(preset) returned \(returned)")
            #expect(returned.contains("alphaHead"), "\(preset) must return the room's lexical match; got \(returned)")
        }

        // The wing without the room still returns the beta lexical twin.
        let wide = try await fixture.dispatcher.dispatch(name: "moot_recall_shaped", arguments: .object([
            "query": .string(query), "filter": .string("unconfirmed"), "wing": .string("Projects"), "limit": .integer(10),
        ]))
        #expect(Self.returnedIDs(wide).map { name[$0] ?? $0 }.contains("betaLexical"))
    }
}
