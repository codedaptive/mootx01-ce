import Foundation
import PersistenceKit

public enum SQLiteLayoutFixtures {
    public enum OldAuditShape: String, CaseIterable, Sendable {
        case shortNames
        case longNames
    }

    public static let kitK = SchemaDeclaration(kitID: "k", version: 1, tables: [])

    public static let migratedAuditColumns = [
        "actor", "after_adj", "after_op", "after_pv", "after_qid", "after_udc",
        "before_adj", "before_op", "before_pv", "before_qid", "before_udc",
        "estate_uuid", "event_id", "hlc", "logical_count", "node_id", "physical_time", "reason", "row_id", "verb",
    ]

    public static func oldAuditTable(_ shape: OldAuditShape) -> String {
        let bitmapAndAnchorColumns = switch shape {
        case .shortNames: """
            "before_adj" INTEGER, "before_op" INTEGER, "before_pv" INTEGER,
            "after_adj" INTEGER NOT NULL, "after_op" INTEGER NOT NULL, "after_pv" INTEGER NOT NULL,
            "before_udc" INTEGER, "before_qid" INTEGER, "after_udc" INTEGER NOT NULL, "after_qid" INTEGER NOT NULL,
            """
        case .longNames: """
            "before_adjective" INTEGER, "before_operational" INTEGER, "before_provenance" INTEGER,
            "after_adjective" INTEGER NOT NULL, "after_operational" INTEGER NOT NULL,
            "after_provenance" INTEGER NOT NULL, "before_lattice_anchor" INTEGER,
            "after_lattice_anchor" INTEGER NOT NULL,
            """
        }
        return """
            CREATE TABLE "_storagekit_audit" (
              "event_id" TEXT NOT NULL, "hlc" INTEGER NOT NULL, "estate_uuid" TEXT NOT NULL,
              "row_id" TEXT NOT NULL, "verb" TEXT NOT NULL,
              \(bitmapAndAnchorColumns)
              "actor" TEXT NOT NULL,
              PRIMARY KEY ("event_id", "hlc")
            );
            CREATE INDEX "_storagekit_audit_hlc" ON "_storagekit_audit" ("hlc");
            """
    }

    public static func buildOldLayout(at url: URL, layoutRow: Int?, shape: OldAuditShape) throws {
        var sql = """
            CREATE TABLE "_storagekit_migrations" (
              "kit_id" TEXT NOT NULL, "version" INTEGER NOT NULL, "applied_at" NOT NULL, PRIMARY KEY ("kit_id"));
            INSERT INTO "_storagekit_migrations" VALUES ('k', 1, 1700000000000);
            """
        if let layoutRow {
            sql += "INSERT INTO \"_storagekit_migrations\" VALUES ('persistence-kit-layout', \(layoutRow), '2024-01-01T00:00:00.000Z');"
        }
        try executeRawFixtureSQL(sql + Self.oldAuditTable(shape), at: url)
    }
}
