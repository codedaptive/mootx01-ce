// DurableSemanticRecallTests.swift
//
// The aria-mcp entry point (AriaMCPMain) lights up semantic recall for a
// durable SQLite estate (a catalog record on the SQLite backend) by calling
// kit.wireGLKSubstores on the opened handle — the post-open wiring
// EstateLifecycle.provision also uses, while keeping the idempotent
// `Estate.create + open` path. These
// tests pin two guarantees:
//
//   1. SEMANTIC RECALL LIT — a durable SQLite estate wired the way AriaMCPMain
//      wires it makes impatiently-filed content immediately searchable via the
//      CorpusBm25/vector lane (a bare `open` leaves those lanes dark).
//   2. RESTART IDEMPOTENT — re-opening the SAME on-disk path in a fresh kit
//      (a second server init) still opens and still recalls the persisted
//      content, proving the wiring does not regress durable restarts.
//
// The tests open the estate in-process (Estate.create + kit.open, the GLK
// format step, then GLK substore wiring) rather than spawning the @main entry
// point, which reads stdin and never returns.

import Testing
import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import CorpusKit
import SynapseKit
import PersistenceKit
import PersistenceKitSQLite
import ServingLib
@testable import AriaMCP

@Suite("Durable SQLite estate — semantic recall wiring (aria-mcp entry point)", .scratchDirectory)
struct DurableSemanticRecallTests {

    /// Open a durable SQLite estate: classify the path before any storage is
    /// built on it, Estate.create + kit.open (idempotent), create the current
    /// GLK layout on a new database or `prepare` an existing one, then
    /// wireGLKSubstores on the same storage. Returns the wired kit + handle + a
    /// dispatcher over them.
    private func openDurableEstate(at path: String)
        async throws -> (ToolDispatcher, GeniusLocusKit, EstateHandle)
    {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "aria-mcp-owner")
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let url = URL(fileURLWithPath: path)
        // A token only for a path with no database yet; nil when a previous
        // server init already wrote the estate here.
        let newDatabase = try EstateDatabaseClassifier.sqliteFile(at: url)
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: url, busyTimeout: 5.0)))

        // Idempotent across restarts: on an existing estate Estate.create
        // rewrites the manifest's owner_identifier (and estate_name when given)
        // and keeps its created_at and last_modified; kit.open re-issues a
        // handle against the existing schema.
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
        let handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)

        if let newDatabase {
            _ = try await GLKMigrationCatalog.createCurrentLayout(
                kit: kit, handle: handle, newDatabase: newDatabase, now: now)
        } else {
            _ = try await GLKMigrationCatalog.prepare(kit: kit, handle: handle, now: now)
        }

        // Semantic-recall wiring through the shared `wireGLKSubstores` seam. It
        // constructs the ATTACHED-mode CorpusContentEngine over the
        // LocusKit-backed adapter (Drawer-ID keyed, no copy lane), registers
        // the engine + its shared VectorStore, and mounts the encode queue.
        // Idempotent, so this re-runs cleanly on an existing on-disk estate.
        try await kit.wireGLKSubstores(for: handle, backingStorage: storage, now: now)

        let dispatcher = ToolDispatcher(kit: kit, handle: handle)
        return (dispatcher, kit, handle)
    }

    /// Extract the text payload from a `textResult` JSONValue.
    private func text(of result: JSONValue) -> String {
        guard case let .object(obj) = result,
              case let .array(content)? = obj["content"],
              case let .object(first)? = content.first,
              case let .string(s)? = first["text"]
        else { return "" }
        // The compact text carries only the count line; subjects and excerpts
        // come from structuredContent.data.results.
        var parts = [s]
        if case let .object(structured)? = obj["structuredContent"],
           case let .object(data)? = structured["data"],
           case let .array(results)? = data["results"] {
            for row in results {
                if case let .object(r) = row {
                    if case let .string(subject)? = r["subject"] { parts.append(subject) }
                    if case let .string(excerpt)? = r["excerpt"] { parts.append(excerpt) }
                }
            }
        }
        return parts.joined(separator: "\n")
    }

    /// A fresh SQLite path in its own subdirectory of ScratchDirectory.active.
    /// The caller removes that subdirectory.
    private func tempEstatePath() -> String {
        let dir = ScratchDirectory.active
            .appendingPathComponent("aria-mcp-durable-\(UUID().uuidString)", isDirectory: true)
        try? FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        return dir.appendingPathComponent("estate.sqlite3").path
    }

    // MARK: - 1. Semantic recall is lit on the durable estate

    @Test func durableEstateLightsSemanticRecall() async throws {
        let path = tempEstatePath()
        defer { try? FileManager.default.removeItem(atPath: (path as NSString).deletingLastPathComponent) }

        let (dispatcher, kit, handle) = try await openDurableEstate(at: path)
        defer { Task { try? await kit.close(handle) } }

        let content = "peregrine falcon stooping dive raptor velocity record"
        _ = try await dispatcher.runFileMemory([
            "content": .string(content),
            "subject": .string(String(content.prefix(120))),
            "location": .string("birds"),
            "impatient": .bool(true),
        ], now: Date(timeIntervalSince1970: 1_700_000_000))

        // Impatient ingest is inline — the CorpusBm25/vector lane must surface it
        // immediately. On a bare `open` (no Corpus registered) this returns no hit.
        let result = try await dispatcher.dispatch(name: "moot_memory_search", arguments: .object([
            "query": .string("peregrine falcon raptor"),
        ]))
        #expect(text(of: result).contains("peregrine falcon"),
            "durable estate must light semantic recall; got: \(text(of: result))")
    }

    // MARK: - 2. Restart idempotency — re-open the same on-disk path

    @Test func durableEstateSurvivesRestartAndStillRecalls() async throws {
        let path = tempEstatePath()
        defer { try? FileManager.default.removeItem(atPath: (path as NSString).deletingLastPathComponent) }

        // First server init: open + wire + file content, then close everything.
        do {
            let (dispatcher, kit, handle) = try await openDurableEstate(at: path)
            let content = "basalt obsidian rhyolite volcanic rock classification notes"
            _ = try await dispatcher.runFileMemory([
                "content": .string(content),
                "subject": .string(String(content.prefix(120))),
                "location": .string("geology"),
                "impatient": .bool(true),
            ], now: Date(timeIntervalSince1970: 1_700_000_000))
            try await kit.close(handle)
        }

        // Second server init over the SAME path: a fresh kit and fresh storage
        // handle re-open the existing on-disk estate. This is the restart case —
        // it must still open and the persisted content must still recall.
        let (dispatcher2, kit2, handle2) = try await openDurableEstate(at: path)
        defer { Task { try? await kit2.close(handle2) } }

        let result = try await dispatcher2.dispatch(name: "moot_memory_search", arguments: .object([
            "query": .string("volcanic rock basalt"),
        ]))
        #expect(text(of: result).contains("basalt obsidian"),
            "re-opened durable estate must still recall persisted content; got: \(text(of: result))")
    }
}
