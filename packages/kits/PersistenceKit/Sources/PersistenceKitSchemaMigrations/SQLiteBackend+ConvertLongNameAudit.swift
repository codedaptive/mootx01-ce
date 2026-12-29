import PersistenceKit
import PersistenceKitSQLite

extension SQLiteBackend {

    private static let longNameAuditRenames: [(String, String)] = [
        ("before_adjective", "before_adj"),
        ("before_operational", "before_op"),
        ("before_provenance", "before_pv"),
        ("after_adjective", "after_adj"),
        ("after_operational", "after_op"),
        ("after_provenance", "after_pv"),
        ("before_lattice_anchor", "before_udc"),
        ("after_lattice_anchor", "after_udc"),
    ]

    func convertLongNameAuditTable() throws {
        let table = "_storagekit_audit"
        guard try mainHasBaseTable(table), try columnExists(table: table, column: "before_adjective") else {
            return
        }
        let quotedTable = SQLQuoting.identifier(table)
        for (long, short) in Self.longNameAuditRenames {
            try renameColumn(quotedTable, from: long, to: short)
        }
        if try columnExists(table: table, column: "before_lattice_qid") {
            try renameColumn(quotedTable, from: "before_lattice_qid", to: "before_qid")
        } else {
            try connection.exec("ALTER TABLE \(quotedTable) ADD COLUMN \"before_qid\" INTEGER")
        }
        if try columnExists(table: table, column: "after_lattice_qid") {
            try renameColumn(quotedTable, from: "after_lattice_qid", to: "after_qid")
        } else {
            try connection.exec(
                "ALTER TABLE \(quotedTable) ADD COLUMN \"after_qid\" INTEGER NOT NULL DEFAULT 0")
        }
    }

    private func renameColumn(_ quotedTable: String, from long: String, to short: String) throws {
        try connection.exec(
            "ALTER TABLE \(quotedTable) RENAME COLUMN \(SQLQuoting.identifier(long)) TO \(SQLQuoting.identifier(short))")
    }
}
