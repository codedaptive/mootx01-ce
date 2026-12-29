#if GLK_MIGRATION_V1_0_TO_V1_1

import Testing
import Foundation
import CorpusKit
import CorpusKitProviders
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import SynapseKit
import EngramLib
import SubstrateTypes
@testable import GeniusLocusKitSchemaMigrations
import SQLCipher
@testable import GeniusLocusKit

// Shared setup for the SharedContentMigrationTests suite: the frozen CorpusKit v3 layout, the
// scratch SQLite storage and the legacy estate builder that overlays the pre-cutover copy lane.
// Over 150 lines: the legacy estate builder and the frozen layout it overlays are one fixture.
// The per-behaviour helpers are in SharedContentMigrationTestsSupport+Helpers.swift.

extension SharedContentMigrationTests {
    /// Frozen shipped v3 layout: the columns of `BundleStore.schemaDeclaration`
    /// (`packages/kits/CorpusKit/Sources/CorpusKit/BundleStore.swift`) without its
    /// full-width clock columns.
    /// R-322 items 1 and 6 require the legacy lane to stay at the v3 layout
    /// that GLK retires at v4, independent of BundleStore's live v5 declaration.
    /// The full-width `physical_time`, `logical_count`, and `node_id` clock
    /// columns belong to v5, not v3; this fixture keeps only the packed `hlc`.
    static let frozenCorpusKitV3 = SchemaDeclaration(
        kitID: "CorpusKit",
        version: 3,
        tables: [
            TableDeclaration(
                name: "chunks",
                columns: [
                    .uuid("id"),
                    .text("source_id", nullable: false),
                    .int("start_offset", nullable: false),
                    .int("length", nullable: false),
                    .text("text", nullable: false),
                    ColumnDeclaration(name: "hlc", type: .hlc, nullable: false),
                    .json("metadata", nullable: false),
                    .timestamp("created_at", nullable: false),
                    .json("ext", nullable: true),
                    .blob("content_hash", nullable: true)
                ],
                primaryKey: ["id"],
                appendOnly: false,
                hashable: true
            ),
            TableDeclaration(
                name: "corpus_metadata",
                columns: [
                    .text("source_id", nullable: false),
                    .blob("merkle_root", nullable: true)
                ],
                primaryKey: ["source_id"]
            )
        ],
        indices: [
            IndexDeclaration(
                name: "idx_chunks_source",
                table: "chunks",
                columns: ["source_id"]
            ),
            IndexDeclaration(
                name: "idx_chunks_hlc",
                table: "chunks",
                columns: ["hlc"]
            )
        ]
    )

    func scratchStorage(at existing: URL? = nil) throws -> (any Storage, URL) {
        let url = existing ?? TestScratch.directory
            .appendingPathComponent("glk-scm-\(UUID().uuidString).sqlite3")
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0)))
        return (storage, url)
    }

    /// Open a GLK estate (no engine registered — kit.open wires none),
    /// capture drawers, and overlay the LEGACY copy lane exactly as the
    /// pre-cutover engine produced it.
    func makeLegacyEstate(
        drawerContents: [String],
        includeOrphanChunk: Bool = false,
        seedProtectedVector: Bool = true,
        installRemovedSourceOwner: Bool = true,
        at existing: URL? = nil
    ) async throws -> (kit: GeniusLocusKit, handle: EstateHandle,
                       storage: any Storage, drawerIDs: [String], url: URL) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "scm-owner")
        let (storage, url) = try scratchStorage(at: existing)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
        // In-memory identity key store: keep this file-backed estate's signing
        // key out of the Keychain (test-loop key-residue fix). File deletion does
        // not dispose Keychain items, so the default store would orphan one entry.
        let handle = try await kit.open(
            storage: storage, owner: owner,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)

        var drawerIDs: [String] = []
        for content in drawerContents {
            let frame = CaptureFrame(
                content: content, channel: .typed, room: "scm",
                latticeAnchor: LatticeAnchor(udcCode: "004"),
                addedBy: "scm-test", embeddingModelID: "scm-v1")
            let drawer = try await kit.capture(handle, frame, now: now.addingTimeInterval(TimeInterval(drawerIDs.count)))
            drawerIDs.append(drawer.id)
        }

        // Overlay the frozen "CorpusKit" v3 copy lane, one chunk row per
        // drawer with VERBATIM text, and one chunk-keyed vector row per chunk.
        try await storage.migrate(to: Self.frozenCorpusKitV3)
        try await storage.migrate(to: VectorStore.schemaDeclaration)
        // The owner of the Drawer-keyed `removed_sources` table; the absent-table
        // case leaves it uninstalled.
        if installRemovedSourceOwner {
            try await storage.migrate(to: RemovedSourceStore.schemaDeclaration)
        }
        for (index, content) in drawerContents.enumerated() {
            let chunkID = Chunk.deriveID(
                sourceID: drawerIDs[index], startOffset: 0, text: content)
            _ = try await storage.rowStore.insert(table: "chunks", values: [
                "id": .uuid(chunkID),
                "source_id": .text(drawerIDs[index]),
                "start_offset": .int(0),
                "length": .int(Int64(content.count)),
                "text": .text(content),
                "hlc": .hlc(HLC(physicalTime: Int64(index + 1), logicalCount: 0, nodeID: 1)),
                "metadata": .json(Data("{}".utf8)),
                "created_at": .timestamp(now),
                "ext": .null
            ])
            _ = try await storage.rowStore.insert(table: "vectors", values: [
                "id": .uuid(UUID()),
                "item_id": .text(chunkID.uuidString),
                "vector_index": .int(0),
                "model_id": .text("corpus-deterministic-v1"),
                "model_version": .text("1.0.0"),
                "kind": .int(0),
                "dim": .int(256),
                "payload": .blob(Data(repeating: UInt8(index + 1), count: 32)),
                "scale": .null,
                "filed_at": .timestamp(now)
            ])
        }
        if includeOrphanChunk {
            let orphanID = Chunk.deriveID(
                sourceID: "ghost-drawer", startOffset: 0, text: "orphaned text")
            _ = try await storage.rowStore.insert(table: "chunks", values: [
                "id": .uuid(orphanID),
                "source_id": .text("ghost-drawer"),
                "start_offset": .int(0),
                "length": .int(13),
                "text": .text("orphaned text"),
                "hlc": .hlc(HLC(physicalTime: 99, logicalCount: 0, nodeID: 1)),
                "metadata": .json(Data("{}".utf8)),
                "created_at": .timestamp(now),
                "ext": .null
            ])
        }
        if seedProtectedVector {
            // An UNRELATED lane's representation, keyed by a Drawer ID under
            // a model the corpus never claims — must survive byte-identically.
            _ = try await storage.rowStore.insert(table: "vectors", values: [
                "id": .uuid(UUID()),
                "item_id": .text(drawerIDs[0]),
                "vector_index": .int(0),
                "model_id": .text("unrelated-lane-v1"),
                "model_version": .text("1.0.0"),
                "kind": .int(0),
                "dim": .int(256),
                "payload": .blob(Data(repeating: 0xEE, count: 32)),
                "scale": .null,
                "filed_at": .timestamp(now)
            ])
        }
        return (kit, handle, storage, drawerIDs, url)
    }
}

#endif
