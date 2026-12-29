import Foundation

extension SQLiteSchema {
    package static let migrationsTableSQL = """
    CREATE TABLE IF NOT EXISTS "_storagekit_migrations" (
      "kit_id" TEXT NOT NULL,
      "version" INTEGER NOT NULL,
      "applied_at" TEXT NOT NULL,
      PRIMARY KEY ("kit_id")
    )
    """

    package static let auditTableSQL = """
    CREATE TABLE IF NOT EXISTS "_storagekit_audit" (
      "event_id" TEXT NOT NULL,
      "hlc" INTEGER NOT NULL,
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
      "physical_time" INTEGER NOT NULL DEFAULT 0,
      "logical_count" INTEGER NOT NULL DEFAULT 0,
      "node_id" INTEGER NOT NULL DEFAULT 0,
      PRIMARY KEY ("event_id", "hlc")
    )
    """

    package static let auditIndexSQL = """
    CREATE INDEX IF NOT EXISTS "_storagekit_audit_row_chrono" ON "_storagekit_audit" ("row_id", "physical_time", "logical_count", "node_id")
    """

    package static let auditHLCIndexSQL = """
    CREATE INDEX IF NOT EXISTS "_storagekit_audit_chrono" ON "_storagekit_audit" ("physical_time", "logical_count", "node_id")
    """

    package static let blobTableSQL = """
    CREATE TABLE IF NOT EXISTS "_storagekit_blobs" (
      "key" TEXT PRIMARY KEY NOT NULL,
      "bytes" BLOB NOT NULL
    )
    """
}
