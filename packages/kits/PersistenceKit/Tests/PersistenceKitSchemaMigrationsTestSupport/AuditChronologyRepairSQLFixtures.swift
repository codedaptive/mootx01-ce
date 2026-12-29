import PersistenceKitSchemaMigrations
import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
import PersistenceKitTestSupport
import PersistenceKitSQLiteConfig
@testable import PersistenceKitSQLite
import SQLCipher

extension AuditRepairFixtures {


    static func legacyAuditDDL(hlcNotNull: Bool) -> String {
        let hlcConstraint = hlcNotNull ? " NOT NULL" : ""
        return #"""
            CREATE TABLE "_storagekit_audit" (
              "event_id" TEXT NOT NULL,
              "hlc" INTEGER\#(hlcConstraint),
              "estate_uuid" TEXT NOT NULL,
              "row_id" TEXT NOT NULL,
              "verb" TEXT NOT NULL,
              "before_adj" INTEGER,
              "before_op" INTEGER,
              "before_pv" INTEGER,
              "after_adj" INTEGER NOT NULL,
              "after_op" INTEGER NOT NULL,
              "after_pv" INTEGER NOT NULL,
              "before_udc" INTEGER,
              "before_qid" INTEGER,
              "after_udc" INTEGER NOT NULL,
              "after_qid" INTEGER NOT NULL,
              "actor" TEXT NOT NULL,
              "reason" TEXT,
              PRIMARY KEY ("event_id", "hlc")
            )
            """#
    }

    static func auditInsertSQL(row: UUID, packed: Int64?, split: [Int64?]? = nil) -> String {
        auditInsertSQL(row: row, packedLiteral: packed.map { "\($0)" } ?? "NULL", split: split)
    }

    static func auditInsertSQL(row: UUID, packedLiteral: String, split: [Int64?]? = nil) -> String {
        var columns = #""event_id", "hlc", "estate_uuid", "row_id", "verb", "after_adj", "after_op", "after_pv", "after_udc", "after_qid", "actor""#
        var values = "'\(UUID().uuidString)', \(packedLiteral), '\(estateText)', '\(row.uuidString)', 'insert', 0, 0, 0, 0, 0, 'tester'"
        if let split {
            columns += #", "physical_time", "logical_count", "node_id""#
            let parts = split.map { value in value.map { "\($0)" } ?? "NULL" }
            values += ", " + parts.joined(separator: ", ")
        }
        return #"INSERT INTO "_storagekit_audit" (\#(columns)) VALUES (\#(values));"#
    }

    static func addChronoColumns(_ handle: OpaquePointer, tail: String) throws {
        for column in ["physical_time", "logical_count", "node_id"] {
            try rawExec(handle, #"ALTER TABLE "_storagekit_audit" ADD COLUMN "\#(column)" INTEGER\#(tail)"#)
        }
    }

    static func indexCountSQL(_ name: String) -> String {
        "SELECT COUNT(*) FROM sqlite_master WHERE type = 'index' AND name = '\(name)'"
    }

    static func configuration(_ url: URL) -> EstateConfiguration {
        EstateConfiguration(estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0))
    }
}
