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

    static func pushRows(_ layout: SplitLayout) -> [PushRow] {
        var tuples: [(packed: Int64, expected: [Int64])] = [
            (packedExact40, [1_099_511_627_775, 0, 0]),
            (packedExact16, [1, 65_535, 0]),
            (packedSigned8, [5, 0, -128]),
            (0, [0, 0, 0]),
            (packedFirst, [1_000_000_000_000, 3, 7]),
        ]
        if layout.missing.isEmpty {
            tuples.append((packedFullWidth, [1_700_000_000_000_000, 7, 3]))
        }
        return tuples.map { tuple in
            var split: [String: Int64] = [:]
            let present = zip(AuditRepairFixtures.splitColumnNames, tuple.expected).filter { layout.present.contains($0.0) }
            for (column, value) in present {
                split[column] = layout.missing.isEmpty ? value : 9
            }
            return PushRow(id: UUID(), packedLiteral: "\(tuple.packed)", split: split, expected: tuple.expected)
        }
    }

    static func buildPushEstate(
        at url: URL,
        split: [String],
        hasReason: Bool,
        omit: String? = nil,
        rows: [PushRow],
        packedIndexes: [String],
        chronoIndexes: Bool,
        ledger: [LedgerEntry]? = nil
    ) throws {
        let handle = try openRawFixture(url)
        defer { sqlite3_close(handle) }
        try disableDQS(handle)
        try rawExec(handle, pushTableDDL(split: split, hasReason: hasReason, omit: omit))
        for row in rows {
            try rawExec(handle, pushInsertSQL(row))
        }
        let indexes = packedIndexDefinitions.filter { index in
            packedIndexes.contains(index.name) && !index.columns.contains(where: { $0 == omit })
        }
        for index in indexes {
            try rawExec(handle, index.ddl)
        }
        if chronoIndexes {
            try rawExec(handle, rowChronoDDL)
            try rawExec(handle, chronoDDL)
        }
        if let ledger {
            try rawExec(handle, #"CREATE TABLE "_storagekit_migrations" ("kit_id" TEXT NOT NULL, "version" INTEGER NOT NULL, "applied_at" NOT NULL, PRIMARY KEY ("kit_id"))"#)
            for (index, entry) in ledger.enumerated() {
                try rawExec(handle, """
                    INSERT INTO "_storagekit_migrations" ("kit_id", "version", "applied_at")
                    VALUES ('\(entry.kitID)', \(index + 1), \(entry.appliedLiteral))
                    """)
            }
        }
    }

    static func pushTableDDL(split: [String], hasReason: Bool, omit: String?) -> String {
        let base: [(name: String, type: String)] = [
            ("event_id", "TEXT NOT NULL"), ("hlc", "INTEGER"), ("estate_uuid", "TEXT NOT NULL"),
            ("row_id", "TEXT NOT NULL"), ("verb", "TEXT NOT NULL"), ("before_adj", "INTEGER"),
            ("before_op", "INTEGER"), ("before_pv", "INTEGER"), ("after_adj", "INTEGER NOT NULL"),
            ("after_op", "INTEGER NOT NULL"), ("after_pv", "INTEGER NOT NULL"), ("before_udc", "INTEGER"),
            ("before_qid", "INTEGER"), ("after_udc", "INTEGER NOT NULL"), ("after_qid", "INTEGER NOT NULL"),
            ("actor", "TEXT NOT NULL"),
        ]
        var definitions = base.filter { $0.name != omit }.map { "\"\($0.name)\" \($0.type)" }
        if hasReason {
            definitions.append("\"reason\" TEXT")
        }
        definitions += split.map { "\"\($0)\" INTEGER NOT NULL DEFAULT 0" }
        if omit == nil {
            definitions.append("PRIMARY KEY (\"event_id\", \"hlc\")")
        }
        return "CREATE TABLE \"_storagekit_audit\" (\n  \(definitions.joined(separator: ",\n  "))\n)"
    }

    static func pushInsertSQL(_ row: PushRow) -> String {
        var columns = ["event_id", "hlc", "estate_uuid", "row_id", "verb", "after_adj", "after_op", "after_pv", "after_udc", "after_qid", "actor"]
        var values = ["'\(UUID().uuidString)'", row.packedLiteral, "'\(estateText)'", "'\(row.id.uuidString)'", "'insert'", "0", "0", "0", "0", "0", "'tester'"]
        for (column, value) in row.split.sorted(by: { $0.key < $1.key }) {
            columns.append(column)
            values.append("\(value)")
        }
        let names = columns.map { "\"\($0)\"" }.joined(separator: ", ")
        return "INSERT INTO \"_storagekit_audit\" (\(names)) VALUES (\(values.joined(separator: ", ")))"
    }
}
