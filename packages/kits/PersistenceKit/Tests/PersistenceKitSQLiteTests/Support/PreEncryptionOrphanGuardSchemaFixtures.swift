// PreEncryptionOrphanGuardSchemaFixtures.swift
// PreEncryptionOrphanGuardTests setup: the schema, the shard SQL, the orphan bytes and the whole-file key.

import Testing
import Foundation
import EstateEncryption
import PersistenceKit
@testable import PersistenceKitSQLite
import PersistenceKitTestSupport

extension PreEncryptionOrphanGuardTests {

    static let schema = SchemaDeclaration(
        kitID: "PreEncryptionOrphan",
        version: 1,
        tables: [TableDeclaration(name: "items",
            columns: [.text("id"), .text("val", nullable: true)],
            primaryKey: ["id"])])

    static let copyItems = "INSERT OR REPLACE INTO items (id, val) SELECT id, val FROM shard.items ORDER BY id"

    static let shardDDL = "CREATE TABLE \"items\" (\"id\" TEXT PRIMARY KEY NOT NULL, \"val\" TEXT)"

    /// Contents of a planted orphan. The guard looks at names only, so the bytes
    /// are arbitrary; they are written so a test can see that nothing touched them.
    static let orphanBytes = Data("orphan".utf8)

    /// A 32-byte whole-file key for the full-database cases. Any 32 bytes will do.
    static let key = Data((0..<32).map { UInt8(truncatingIfNeeded: $0 &* 17 &+ 9) })
}
