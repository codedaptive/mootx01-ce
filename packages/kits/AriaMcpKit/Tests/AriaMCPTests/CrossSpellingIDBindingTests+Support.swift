// CrossSpellingIDBindingTests+Support.swift: the estate harness, Rust-spelled planting and call readers shared by the suite.

import Testing
import Foundation
import GeniusLocusKit
@testable import LocusKit // @testable: Estate.store, DrawerStore.addDrawer and Estate.addTunnel are internal
import PersistenceKit
import PersistenceKitInMemory
import ServingLib
@testable import AriaMCP

// Pin fixture filing independently of wall-clock dispatch and trace reads.
private let fixtureCaptureInstant = Date(timeIntervalSince1970: 1_700_000_000)

extension CrossSpellingIDBindingTests {

    // MARK: - Harness

    /// Dispatcher plus the estate it serves, sharing one InMemoryStorage.
    struct TestHarness {
        let dispatcher: ARIA_MCPDispatcher
        /// The LocusKit estate on the same storage: plants Rust-spelled drawers
        /// (`estate.store.addDrawer`) and tunnels (`estate.addTunnel`).
        let estate: LocusKit.Estate
        let kit: GeniusLocusKit
        let handle: EstateHandle
        /// Raw row access, to prove the stored spelling and to change a row
        /// below the surface under test.
        let storage: InMemoryStorage
    }

    func makeHarness(_ name: String) async throws -> TestHarness {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "xspell-\(name)")
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)
        )
        let estate = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixtureCaptureInstant)
        let handle = try await kit.open(
            storage: storage,
            owner: owner,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: fixtureCaptureInstant
        )
        let info = ARIA_MCPDispatcher.ServerInfo(name: "ARIA_MCP", version: "test")
        let tooling = ToolDispatcher(kit: kit, handle: handle)
        return TestHarness(
            dispatcher: ARIA_MCPDispatcher(info: info, tooling: tooling),
            estate: estate, kit: kit, handle: handle, storage: storage
        )
    }

    /// Plant a drawer whose id is stored in Rust's lowercase spelling.
    ///
    /// A seed drawer is captured through the kit first so the planted row
    /// carries a real parent node and legal initial bitmaps; the planted row
    /// copies them under the lowercase id. The raw read-back proves the stored
    /// bytes are the lowercase spelling and that no uppercase row exists.
    @discardableResult
    func plantRustSpelled(
        _ id: UUID, content: String, room: String = "xspell/room", in h: TestHarness
    ) async throws -> String {
        let lower = id.uuidString.lowercased()
        #expect(lower != id.uuidString, "fixture id must carry hex letters so the spellings differ")
        let seed = try await h.kit.capture(h.handle, CaptureFrame(
            content: "seed for \(content)", channel: .typed, room: room,
            latticeAnchor: .udc("004"), addedBy: "xspell-tests", embeddingModelID: "test-model-v1"), now: fixtureCaptureInstant)
        try await h.estate.store.addDrawer(Drawer(
            id: lower, content: content, parentNodeId: seed.parentNodeId,
            addedBy: seed.addedBy, filedAt: seed.filedAt,
            embeddingModelID: seed.embeddingModelID,
            provenance: seed.provenance, adjectiveBitmap: seed.adjectiveBitmap,
            operationalBitmap: seed.operationalBitmap, udcCode: seed.udcCode), now: fixtureCaptureInstant)
        #expect(try await rawDrawerRows(lower, in: h).count == 1, "planted row is stored under the lowercase id")
        #expect(try await rawDrawerRows(id.uuidString, in: h).isEmpty, "no row is stored under the uppercase id")
        return lower
    }

    /// The `drawers` rows whose id column holds exactly `text`.
    func rawDrawerRows(_ text: String, in h: TestHarness) async throws -> [StorageRow] {
        try await h.storage.rowStore.query(
            table: "drawers", where: .eq(Column(table: "drawers", name: "id"), .text(text)))
    }

    /// The planted drawer read back by its stored spelling.
    func storedDrawer(_ storedID: String, in h: TestHarness) async throws -> Drawer {
        let rows = try await h.kit.getDrawers(in: h.handle, ids: [storedID], hydrationLevel: .structured)
        return try #require(rows.first(where: { $0.id == storedID }), "drawer \(storedID) must read back")
    }

    /// A tunnel between two endpoint texts, in the given lifecycle.
    func tunnel(
        id: String = UUID().uuidString, from source: String, to target: String,
        lifecycle: TunnelLifecycle, kind: TunnelKind = .references
    ) -> Tunnel {
        Tunnel(
            id: id,
            sourceWing: "xspell", sourceRoom: "room",
            sourceDrawerId: source,
            targetWing: "xspell", targetRoom: "room",
            targetDrawerId: target,
            label: "relates",
            kind: kind,
            adjectiveBitmap: 0,
            operationalBitmap: Int64(lifecycle.rawValue) << 3,
            provenanceBitmap: 0,
            addedBy: "xspell-tests",
            filedAt: Date(timeIntervalSinceReferenceDate: 0),
            tombstonedAt: nil,
            removedByBatch: nil,
            orderKey: nil
        )
    }

    /// One `tools/call` through the JSON-RPC dispatcher; returns the call result.
    func call(_ name: String, _ args: [String: JSONValue], in h: TestHarness) async throws -> JSONValue {
        let request = JSONRPCRequest(
            id: .integer(1), method: "tools/call",
            params: .object(["name": .string(name), "arguments": .object(args)]))
        let response = try #require(await h.dispatcher.handle(request), "\(name) must answer")
        guard case .result(let result) = response.payload else {
            Issue.record("\(name) returned a JSON-RPC error: \(response)")
            return .null
        }
        return result
    }

    func isError(_ result: JSONValue) -> Bool {
        result.objectValue?["isError"]?.boolValue ?? false
    }

    func errorCode(_ result: JSONValue) -> String? {
        result.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue?["code"]?.stringValue
    }

    func text(_ result: JSONValue) -> String {
        result.objectValue?["content"]?.arrayValue?.first?.objectValue?["text"]?.stringValue ?? ""
    }

    func data(_ result: JSONValue) -> [String: JSONValue]? {
        result.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue
    }

    // MARK: - Fact and drawer-row helpers

    func plantFact(sourceID: String, in h: TestHarness) async throws {
        try await h.estate.store.addKGFact(KGFact(
            subject: "CrossSpellingFact", predicate: "cites", object: "source",
            sourceDrawerID: sourceID, filedAt: Date(timeIntervalSince1970: 1_791_220_950)))
    }

    func setSourceBitmap(_ storedID: String, bitmap: Int64, in h: TestHarness) async throws {
        _ = try await h.storage.rowStore.update(table: "drawers",
            values: ["adjectiveBitmap": .bitmap(bitmap)],
            where: .eq(Column(table: "drawers", name: "id"), .text(storedID)))
    }

    func factSearch(in h: TestHarness) async throws -> JSONValue {
        let result = try await call("moot_fact_search", ["query": .string("CrossSpellingFact")], in: h)
        #expect(!isError(result), "fact_search must succeed; got: \(result)")
        return result
    }

    func setDrawerValue(_ id: String, column: String, value: TypedValue, in h: TestHarness) async throws {
        _ = try await h.storage.rowStore.update(table: "drawers", values: [column: value],
            where: .eq(Column(table: "drawers", name: "id"), .text(id)))
    }

    func plantDuplicate(_ id: UUID, template: String, in h: TestHarness) async throws {
        let source = try await storedDrawer(template, in: h)
        try await h.estate.store.addDrawer(Drawer(
            id: id.uuidString, content: "uppercase duplicate", parentNodeId: source.parentNodeId,
            addedBy: source.addedBy, filedAt: source.filedAt, eventTime: Self.upperEvent,
            embeddingModelID: source.embeddingModelID, provenance: source.provenance,
            adjectiveBitmap: source.adjectiveBitmap, operationalBitmap: source.operationalBitmap), now: fixtureCaptureInstant)
        #expect(try await rawDrawerRows(template, in: h).count == 1, "first stored copy remains")
        #expect(try await rawDrawerRows(id.uuidString, in: h).count == 1, "second stored copy exists independently")
    }
}
