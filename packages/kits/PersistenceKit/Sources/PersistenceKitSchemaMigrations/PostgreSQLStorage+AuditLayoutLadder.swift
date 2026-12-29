import PersistenceKitPostgreSQL
import PersistenceKit

extension PostgreSQLStorage {

    static let auditLayoutKitID = "persistence-kit-audit"

    static func auditLayoutLadder() -> SchemaDeclaration {
        SchemaDeclaration(
            kitID: auditLayoutKitID,
            version: 1,
            tables: [],
            migrations: [
                Migration(
                    fromVersion: 0,
                    toVersion: 1,
                    operations: [
                        .custom(sqlite: nil, postgresql: #"""
        DO $$
        BEGIN
          IF EXISTS (SELECT 1 FROM information_schema.columns WHERE table_schema = current_schema()
                     AND table_name = '_storagekit_audit' AND column_name = 'hlc_packed') THEN
            ALTER TABLE "_storagekit_audit" ADD COLUMN IF NOT EXISTS "reason" TEXT;
            ALTER TABLE "_storagekit_audit"
              ADD COLUMN "physical_time" BIGINT,
              ADD COLUMN "logical_count" BIGINT,
              ADD COLUMN "node_id" BIGINT;
            UPDATE "_storagekit_audit" SET
              "physical_time" = ("hlc_packed" & 1099511627775),
              "logical_count" = (("hlc_packed" >> 40) & 65535),
              "node_id" = CASE WHEN (("hlc_packed" >> 56) & 255) >= 128
                               THEN (("hlc_packed" >> 56) & 255) - 256
                               ELSE (("hlc_packed" >> 56) & 255) END;
            ALTER TABLE "_storagekit_audit"
              ALTER COLUMN "physical_time" SET NOT NULL,
              ALTER COLUMN "logical_count" SET NOT NULL,
              ALTER COLUMN "node_id" SET NOT NULL;
            DROP INDEX IF EXISTS "idx_audit_hlc";
            DROP INDEX IF EXISTS "idx_audit_row_id";
            ALTER TABLE "_storagekit_audit" RENAME COLUMN "hlc_packed" TO "hlc";
            ALTER TABLE "_storagekit_audit" RENAME COLUMN "before_adj" TO "before_adjective";
            ALTER TABLE "_storagekit_audit" RENAME COLUMN "before_op" TO "before_operational";
            ALTER TABLE "_storagekit_audit" RENAME COLUMN "before_prov" TO "before_provenance";
            ALTER TABLE "_storagekit_audit" RENAME COLUMN "after_adj" TO "after_adjective";
            ALTER TABLE "_storagekit_audit" RENAME COLUMN "after_op" TO "after_operational";
            ALTER TABLE "_storagekit_audit" RENAME COLUMN "after_prov" TO "after_provenance";
            ALTER TABLE "_storagekit_audit" RENAME COLUMN "before_udc" TO "before_lattice_anchor";
            ALTER TABLE "_storagekit_audit" RENAME COLUMN "before_qid" TO "before_lattice_qid";
            ALTER TABLE "_storagekit_audit" RENAME COLUMN "after_udc" TO "after_lattice_anchor";
            ALTER TABLE "_storagekit_audit" RENAME COLUMN "after_qid" TO "after_lattice_qid";
            ALTER TABLE "_storagekit_audit"
              ALTER COLUMN "event_id" TYPE TEXT USING upper("event_id"::text),
              ALTER COLUMN "estate_uuid" TYPE TEXT USING upper("estate_uuid"::text),
              ALTER COLUMN "row_id" TYPE TEXT USING upper("row_id"::text),
              ALTER COLUMN "after_lattice_qid" SET DEFAULT 0;
            CREATE INDEX IF NOT EXISTS "_storagekit_audit_row_chrono" ON "_storagekit_audit" ("row_id", "physical_time", "logical_count", "node_id");
            CREATE INDEX IF NOT EXISTS "_storagekit_audit_chrono" ON "_storagekit_audit" ("physical_time", "logical_count", "node_id");
          END IF;
        END
        $$
        """#),
                    ]
                ),
            ]
        )
    }
}
