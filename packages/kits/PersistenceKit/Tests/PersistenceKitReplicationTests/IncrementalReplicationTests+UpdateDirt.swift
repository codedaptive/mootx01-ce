// IncrementalReplicationTests+UpdateDirt.swift

import Testing
import Foundation
import SQLCipher
import PersistenceKitTestSupport
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
// @testable import for dirtySet (internal) and DirtySet.accumulate/count inspection.
@testable import PersistenceKitReplication

extension IncrementalReplicationTests {
    // MARK: - §10.D Update dirt follows the primary key (B-20)
    //
    // An update change can carry its post-update row. It names its row only when
    // its values include the primary key and changedColumns is known and holds no
    // primary-key column (ASCII case-insensitive): a key rewrite named under the
    // new key would leave the old key's row unreconciled at the destination.

    @Test func sqliteUpdateKeepingPrimaryKeyMarksRowDirt() async throws {
        let (source, destination, session, _, rowID) = try await sqliteSessionAfterUpdate { rows, rowID in
            _ = try await rows.update(
                table: "items", values: ["adjective_bitmap": .bitmap(0b0110)],
                where: .eq(Column(table: "items", name: "id"), .uuid(rowID)))
        }
        #expect(await session.dirtySet.pendingRescanTables() == [], "an update keeping the key needs no re-scan")
        let drained = await session.dirtySet.drain()
        #expect(drained.keys.map(\.table) == ["items"], "the update names exactly its row")
        #expect(drained.keys.first?.pkValues == ["id": .uuid(rowID)], "the dirty key is the updated row's key")
        await source.close()
        await destination.close()
    }

    @Test func sqliteUpdateRewritingPrimaryKeyMarksTableForRescan() async throws {
        let newID = UUID()
        let (source, destination, session, cursor, rowID) = try await sqliteSessionAfterUpdate { rows, rowID in
            _ = try await rows.update(
                table: "items", values: ["id": .uuid(newID)],
                where: .eq(Column(table: "items", name: "id"), .uuid(rowID)))
        }
        #expect(await session.dirtySet.pendingRescanTables() == ["items"], "a key rewrite marks its table for re-scan")
        #expect(await session.dirtySet.count() == 0, "a key rewrite names no row")
        let outcome = try await session.sync(from: source, to: destination, fromCursor: cursor)
        #expect(outcome.rescannedTables == ["items"])
        #expect(try await itemIDs(destination) == [.uuid(newID)],
                "the destination holds the rewritten row and not the old key's row \(rowID)")
        await source.close()
        await destination.close()
    }

    @Test func sqliteDifferentlyCasedPrimaryKeyRewriteMarksTableForRescan() async throws {
        let newID = UUID()
        let (source, destination, session, cursor, rowID) = try await sqliteSessionAfterUpdate { rows, rowID in
            _ = try await rows.update(
                table: "items", values: ["ID": .uuid(newID)],
                where: .eq(Column(table: "items", name: "id"), .uuid(rowID)))
        }
        #expect(await session.dirtySet.pendingRescanTables() == ["items"],
                "SET \"ID\" rewrites primary-key column id, so the table is marked for re-scan")
        #expect(await session.dirtySet.count() == 0, "a key rewrite names no row")
        let outcome = try await session.sync(from: source, to: destination, fromCursor: cursor)
        #expect(outcome.rescannedTables == ["items"])
        #expect(try await itemIDs(destination) == [.uuid(newID)],
                "the destination holds the rewritten row and not the old key's row \(rowID)")
        await source.close()
        await destination.close()
    }

    @Test func updateChangeWithoutChangedColumnsMarksTableForRescan() async throws {
        let source = try await makeIncrementalInMemory()
        let session = IncrementalReplicationSession.start(
            source: source, schema: IncSyntheticSchema.declaration
        )
        let rowID = UUID()
        await session.dirtySet.accumulate(TableChange(
            table: "items", event: .update, rowKey: rowID, values: itemRow(id: rowID), changedColumns: nil
        ))
        #expect(await session.dirtySet.pendingRescanTables() == ["items"],
                "an update whose changedColumns is unknown may have rewritten the key, so its table is re-scanned")
        #expect(await session.dirtySet.count() == 0, "such an update names no row")
    }
}
