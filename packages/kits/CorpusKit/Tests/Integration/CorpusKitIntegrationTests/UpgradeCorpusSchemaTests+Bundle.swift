import CorpusKitSchemaMigrations
import CorpusKitTestSupport
import Foundation
import PersistenceKit
import PersistenceKitSchemaMigrations
import SQLite3
import SubstrateTypes
import SynapseKit
import Testing
@testable import CorpusKit
@testable import PersistenceKitSQLite

extension UpgradeCorpusSchemaTests {
    @Test(arguments: [(false, false), (true, false), (true, true)])
    func storedVersion3MigratesTo5(populated: Bool, stamped: Bool) async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let storage = try makeScratchStorage()
            if populated {
                try await LegacyBundleFixture.buildLegacyV3BundleStore(storage: storage)
            } else {
                try await storage.migrate(to: LegacyBundleFixture.legacyBundleStoreV3Declaration)
            }
            if stamped {
                for column in ["physical_time", "logical_count", "node_id"] {
                    _ = try bundleSQL(storage, "ALTER TABLE chunks ADD COLUMN \(column) INTEGER NOT NULL DEFAULT 0",
                                      flags: SQLITE_OPEN_READWRITE)
                }
            }
            let before = try await bundleStoreSnapshot(storage)
            #expect(before.version == 3)
            #expect(before.rows["chunks"]?.count == (populated ? 2 : 0))
            #expect(before.rows["corpus_metadata"]?.count == (populated ? 2 : 0))
            #expect(before.schema.contains { row in row[1] == "idx_chunks_hlc" && row[3].contains("\"hlc\"") })
            await expectLegacyRefusals(storage, version: 3)
            #expect(try await bundleStoreSnapshot(storage) == before)
            if !stamped { await expectLegacyColumnsAbsent(storage) }

            try await upgrade(storage)
            let after = try await bundleStoreSnapshot(storage)
            #expect(after.version == 5)
            #expect(after.schema.contains { row in
                row[1] == "idx_chunks_hlc" && row[3].hasSuffix("(\"physical_time\", \"logical_count\", \"node_id\", \"id\")")
            })
            var expected = before.rows
            expected["chunks"] = try #require(before.rows["chunks"]).map { row in
                var stamped = row
                stamped["physical_time"] = .int(row["source_id"] == .text("drawer-legacy-1")
                    ? 1_099_511_627_777 : 1_099_511_627_778)
                stamped["logical_count"] = .int(0)
                stamped["node_id"] = .int(1)
                return stamped
            }
            #expect(after.rows == expected)
            await storage.close()
        }
    }

    @Test func storedVersion3FillFailureRollsBack() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let storage = try makeScratchStorage()
            try await LegacyBundleFixture.buildLegacyV3BundleStore(storage: storage)
            let changed = try bundleSQL(storage, """
                UPDATE chunks SET id = 'bad-uuid' WHERE source_id = 'drawer-legacy-2' RETURNING id
                """, flags: SQLITE_OPEN_READWRITE)
            #expect(changed == [["bad-uuid"]])
            let chunks = """
                SELECT id, source_id, start_offset, length, text, hlc, quote(metadata), created_at,
                       quote(ext), quote(content_hash) FROM chunks ORDER BY id
                """
            let metadata = "SELECT source_id, quote(merkle_root) FROM corpus_metadata ORDER BY source_id"
            let schema = try bundleSchemaSnapshot(storage)
            let rows = try bundleSQL(storage, chunks)
            let roots = try bundleSQL(storage, metadata)
            do {
                try await upgrade(storage)
                Issue.record("Migration accepted a corrupt chunk")
            } catch CorpusKitError.storeUnavailable(let message) {
                #expect(message.hasPrefix("corpus migrate CorpusKit: "))
                #expect(message.contains("bad-uuid"))
            }
            #expect(try await storage.currentSchemaVersion(for: "CorpusKit") == 3)
            await expectLegacyColumnsAbsent(storage)
            #expect(try bundleSchemaSnapshot(storage) == schema)
            #expect(try bundleSQL(storage, chunks) == rows)
            #expect(try bundleSQL(storage, metadata) == roots)
            await storage.close()
        }
    }

    @Test func storedVersion4RetiredLayoutIsRefusedByOpenAndLeftAloneByUpgrade() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let storage = try makeScratchStorage()
            try await storage.migrate(to: SchemaDeclaration(kitID: "CorpusKit", version: 4, tables: []))
            let before = try await bundleStoreSnapshot(storage)
            #expect(before.version == 4)
            #expect(before.schema.isEmpty)
            #expect(before.rows.isEmpty)
            await expectLegacyRefusals(storage, version: 4)
            let bytes = try databaseBytes(storage)
            try await upgrade(storage)
            #expect(try databaseBytes(storage) == bytes)
            #expect(try await bundleStoreSnapshot(storage) == before)
            #expect(try await !storage.tableExists("chunks"))
            #expect(try await !storage.tableExists("corpus_metadata"))
            await storage.close()
        }
    }
}
