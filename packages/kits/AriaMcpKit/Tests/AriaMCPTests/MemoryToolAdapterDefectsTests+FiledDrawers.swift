// MemoryToolAdapterDefectsTests+FiledDrawers.swift
//
// What a memory write files: create's provenance, every write searchable once the encode
// queue drains, and the "default" embedding model id on every write.

import Testing
import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import ServingLib
@testable import AriaMCP

/// A fresh storage did not classify as new, so there is no token to create its
/// estate's current layout with.
private struct NotANewEstateDatabase: Error {
    let state: EstateDatabaseState
}

extension MemoryToolAdapterDefectsTests {

    // MARK: - Create provenance

    /// A created drawer is unconfirmed, filed as mcpAgent, from an imported source.
    @Test("create files the drawer unconfirmed, as mcpAgent, from an imported source (pin)")
    func createStoresProvenance() async throws {
        let (kit, handle, dispatcher) = try await makeHarness()
        try await createFile(dispatcher, path: "/memories/prov.txt", body: "provenance body")

        let drawers = try await kit.allDrawers(in: handle, hydrationLevel: .full, limit: nil)
        let stored = drawers.filter { $0.content == "provenance body" }
        #expect(stored.count == 1, "one drawer must hold the created body; found \(stored.count)")
        guard let drawer = stored.first else { return }
        #expect(drawer.confirmation == .unconfirmed, "got confirmation \(drawer.confirmation)")
        #expect(drawer.channel == .mcpAgent, "got channel \(drawer.channel)")
        #expect(drawer.sourceType == .imported, "got source type \(drawer.sourceType)")
    }

    // MARK: - Memory writes are searchable after drain

    /// The result rows of a `moot_memory_search` call (`structuredContent.data.results`).
    private func searchRows(
        _ dispatcher: ToolDispatcher, _ arguments: [String: JSONValue]
    ) async throws -> [JSONValue] {
        let reply = try await dispatcher.dispatch(name: "moot_memory_search", arguments: .object(arguments))
        return reply.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["results"]?.arrayValue ?? []
    }

    /// Assert that `token` names exactly one live drawer, and that the unscoped search and
    /// the scoped search (wing memories, filter unconfirmed) for `token` both return a row
    /// whose `memory_id` is that drawer's id. A non-empty reply is not enough: the estate's
    /// charter-hint rows match a bare query, so only the drawer's own id proves the drawer
    /// is searchable. Returns the ids of the live drawers that hold `token`. Every message
    /// names `step`.
    private func expectLiveDrawerFound(
        _ kit: GeniusLocusKit, _ handle: EstateHandle, _ dispatcher: ToolDispatcher,
        _ token: String, step: String
    ) async throws -> Set<UUID> {
        let drawers = try await kit.allDrawers(in: handle, hydrationLevel: .full, limit: nil)
        let holding = drawers.filter { $0.content.contains(token) }
        let live = Set(holding
            .filter { $0.tombstonedAt == nil && !$0.isKnewPast && !$0.isTerminal }
            .compactMap { UUID(uuidString: $0.id) })
        #expect(live.count == 1,
                "step \(step): exactly one live drawer must hold \(token) after drain; found \(live.count) live of \(holding.count) holding it")
        guard live.count == 1, let liveID = live.first else { return live }

        let forms: [(form: String, arguments: [String: JSONValue])] = [
            ("unscoped", ["query": .string(token)]),
            ("scoped", [
                "query": .string(token),
                "wing": .string("memories"),
                "filter": .string("unconfirmed"),
            ]),
        ]
        for (form, arguments) in forms {
            let rows = try await searchRows(dispatcher, arguments)
            let rowIDs = Set(rows
                .compactMap { $0.objectValue?["memory_id"]?.stringValue }
                .compactMap { UUID(uuidString: $0) })
            #expect(rowIDs.contains(liveID),
                    "step \(step): \(form) search for \(token) must return the live drawer \(liveID); rows \(rowIDs)")
        }
        return live
    }

    /// Each write the adapter makes is searchable once the encode queue drains. Create,
    /// str_replace, insert and rename each file or supersede a drawer, and after the
    /// rename the search row is the live drawer, never the withdrawn one.
    @Test("memory writes are searchable after drain: create, str_replace, insert, rename (pin)")
    func memoryToolDrawersAreSearchableAfterDrain() async throws {
        let (kit, handle, dispatcher) = try await makeSemanticHarness()

        // a. create
        try await createFile(dispatcher, path: "/memories/searchable.md", body: "zephyrquartz")
        try await kit.awaitEncodeDrain(for: handle)
        let idA = try await expectLiveDrawerFound(kit, handle, dispatcher, "zephyrquartz", step: "a (create)")

        // b. str_replace introduces xylophonic
        let edited = try await memory(dispatcher, [
            "command": .string("str_replace"),
            "path": .string("/memories/searchable.md"),
            "old_str": .string("zephyrquartz"),
            "new_str": .string("zephyrquartz xylophonic"),
        ])
        #expect(text(of: edited) == Self.editedReply, "step b (str_replace): got: \(text(of: edited))")
        try await kit.awaitEncodeDrain(for: handle)
        let idB = try await expectLiveDrawerFound(kit, handle, dispatcher, "xylophonic", step: "b (str_replace)")
        // The copy filed at step a is superseded by the str_replace and must be withdrawn.
        try await expectWithdrawn(kit, handle, path: "/memories/searchable.md", idA, step: "b (str_replace)")

        // c. insert marmalade at line 0
        let inserted = try await memory(dispatcher, [
            "command": .string("insert"),
            "path": .string("/memories/searchable.md"),
            "insert_line": .integer(0),
            "insert_text": .string("marmalade"),
        ])
        #expect(text(of: inserted) == "The file /memories/searchable.md has been edited.",
                "step c (insert): got: \(text(of: inserted))")
        try await kit.awaitEncodeDrain(for: handle)
        _ = try await expectLiveDrawerFound(kit, handle, dispatcher, "marmalade", step: "c (insert)")
        // The copies filed at steps a and b are both superseded by now.
        try await expectWithdrawn(kit, handle, path: "/memories/searchable.md", idA.union(idB), step: "c (insert)")

        // d. rename to renamed.md; the source drawer is withdrawn and a live copy is filed
        let renamed = try await memory(dispatcher, [
            "command": .string("rename"),
            "old_path": .string("/memories/searchable.md"),
            "new_path": .string("/memories/renamed.md"),
        ])
        #expect(text(of: renamed) == "Successfully renamed /memories/searchable.md to /memories/renamed.md",
                "step d (rename): got: \(text(of: renamed))")
        try await kit.awaitEncodeDrain(for: handle)
        let liveIDs = try await expectLiveDrawerFound(kit, handle, dispatcher, "marmalade", step: "d (rename)")

        // The scoped search returns the live drawer alone: the withdrawn source is no row.
        let rows = try await searchRows(dispatcher, [
            "query": .string("marmalade"),
            "wing": .string("memories"),
            "filter": .string("unconfirmed"),
        ])
        let rowIDs = Set(rows
            .compactMap { $0.objectValue?["memory_id"]?.stringValue }
            .compactMap { UUID(uuidString: $0) })
        #expect(rowIDs == liveIDs,
                "step d (rename): the search row must be the live drawer, not the withdrawn one; rows \(rowIDs) live \(liveIDs)")
    }

    // MARK: - Embedding model id

    /// Assert that the live drawers for `path` exist and each records the embedding model id "default".
    private func expectDefaultEmbedding(
        _ kit: GeniusLocusKit, _ handle: EstateHandle, path: String, step: String,
        sourceLocation: SourceLocation = #_sourceLocation
    ) async throws {
        let live = try await liveMemories(kit, handle, path: path)
        #expect(!live.isEmpty, "step \(step): a live drawer must exist at \(path)", sourceLocation: sourceLocation)
        let ids = live.map(\.embeddingModelID)
        #expect(ids.allSatisfy { $0 == "default" },
                "step \(step): every drawer for \(path) must record embedding model id \"default\"; got \(ids)",
                sourceLocation: sourceLocation)
    }

    @Test("memory writes record the \"default\" embedding model id: create, str_replace, insert, rename")
    func memoryToolDrawersRecordDefaultEmbeddingId() async throws {
        let (kit, handle, dispatcher) = try await makeHarness()

        try await createFile(dispatcher, path: "/memories/emb.txt", body: "a\nb")
        try await expectDefaultEmbedding(kit, handle, path: "/memories/emb.txt", step: "create")

        let edited = try await replaceA(dispatcher, path: "/memories/emb.txt", with: "A")
        #expect(text(of: edited) == Self.editedReply, "step str_replace: got: \(text(of: edited))")
        try await expectDefaultEmbedding(kit, handle, path: "/memories/emb.txt", step: "str_replace")

        let inserted = try await memory(dispatcher, [
            "command": .string("insert"),
            "path": .string("/memories/emb.txt"),
            "insert_line": .integer(0),
            "insert_text": .string("z"),
        ])
        #expect(text(of: inserted) == "The file /memories/emb.txt has been edited.",
                "step insert: got: \(text(of: inserted))")
        try await expectDefaultEmbedding(kit, handle, path: "/memories/emb.txt", step: "insert")

        let renamed = try await memory(dispatcher, [
            "command": .string("rename"),
            "old_path": .string("/memories/emb.txt"),
            "new_path": .string("/memories/emb2.txt"),
        ])
        #expect(text(of: renamed) == "Successfully renamed /memories/emb.txt to /memories/emb2.txt",
                "step rename: got: \(text(of: renamed))")
        try await expectDefaultEmbedding(kit, handle, path: "/memories/emb2.txt", step: "rename")
    }

    /// A corpus-wired estate on a new in-memory storage: the new-database token minted
    /// before `Estate.create`, `kit.open`, the current GLK layout created and stamped with
    /// that token, then `wireGLKSubstores` on the same storage.
    /// Without the wiring the encode queue drains into nothing and search finds no drawer.
    private func makeSemanticHarness() async throws -> (GeniusLocusKit, EstateHandle, ToolDispatcher) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "memory-tool-defects-tests")
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)
        )
        let state = try await EstateDatabaseClassifier.classify(storage: storage)
        guard case .new(let newDatabase) = state else { throw NotANewEstateDatabase(state: state) }
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Self.fixtureCaptureInstant)
        let handle = try await kit.open(
            storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(),
            now: Self.fixtureCaptureInstant)
        _ = try await GLKMigrationCatalog.createCurrentLayout(
            kit: kit, handle: handle, newDatabase: newDatabase, now: Self.fixtureCaptureInstant)
        try await kit.wireGLKSubstores(for: handle, backingStorage: storage, now: Self.fixtureCaptureInstant)
        return (kit, handle, ToolDispatcher(kit: kit, handle: handle, environment: ["MOOTX01_MEMORY_TOOL": "1"]))
    }

    /// The live drawer ids for `path`, as UUIDs.
    private func liveIDs(
        _ kit: GeniusLocusKit, _ handle: EstateHandle, path: String
    ) async throws -> Set<UUID> {
        let live = try await liveMemories(kit, handle, path: path)
        return Set(live.compactMap { UUID(uuidString: $0.id) })
    }

    // MARK: - Helper: superseded copies are withdrawn

    /// Assert that none of `ids` is still a live drawer for `path`. A copy that a later write
    /// superseded must be withdrawn, not searchable beside its replacement.
    private func expectWithdrawn(
        _ kit: GeniusLocusKit, _ handle: EstateHandle, path: String, _ ids: Set<UUID>, step: String,
        sourceLocation: SourceLocation = #_sourceLocation
    ) async throws {
        let stillLive = try await liveIDs(kit, handle, path: path).intersection(ids)
        #expect(stillLive.isEmpty,
                "step \(step): a copy filed before this write must be withdrawn; still live \(stillLive)",
                sourceLocation: sourceLocation)
    }
}
