import Foundation
import Testing
import PersistenceKit
@testable import PersistenceKitSQLite
import SQLCipher

enum BPlacement: String, CaseIterable { case walOnly, checkpointed }
let replacementBSchema = SchemaDeclaration(kitID: "CloseB", version: 1,
    tables: [TableDeclaration(name: "b_rows", columns: [.text("id")], primaryKey: ["id"])])

func buildReplacementB(_ path: String, placement: BPlacement) async throws {
    var storage: SQLiteStorage? = try await admitEmpty(path)
    try await storage?.open(schema: replacementBSchema)
    for id in ["b-one", "b-two", "b-three"] {
        _ = try await storage?.rowStore.insert(table: "b_rows", values: ["id": .text(id)])
    }
    #expect(try await storage?.rowStore.count(table: "b_rows", where: nil) == 3)
    if placement == .walOnly {
        await storage?.failNextSynchronousRestores(2)
        do {
            try await storage?.withBulkWrites(options: .relaxedDurability) {}
            Issue.record("Expected a synchronous restore error")
        } catch StorageError.backendError(let underlying) {
            #expect(underlying.contains("synchronous restore"))
        }
    }
    await storage?.close()
    storage = nil
    if placement == .walOnly { #expect(try fileSize(path + "-wal") > 32) }
    var handle: OpaquePointer?
    let url = URL(fileURLWithPath: path).absoluteString + "?immutable=1"
    let rc = try SQLiteOpen.sqliteOpenV2(url, &handle, SQLITE_OPEN_READONLY | SQLITE_OPEN_URI, nil)
    try #require(rc == SQLITE_OK)
    #expect(try rawScalar(handle, "SELECT count(*) FROM sqlite_master WHERE name='b_rows'") ==
            (placement == .walOnly ? "0" : "1"))
    if placement == .checkpointed {
        #expect(try rawScalar(handle, "SELECT group_concat(id, ',') FROM (SELECT id FROM b_rows ORDER BY id)") == "b-one,b-three,b-two")
    }
    try #require(sqlite3_close(handle) == SQLITE_OK)
}
