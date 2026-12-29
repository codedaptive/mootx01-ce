import Foundation
import SQLCipher
import Testing

func seedV3Database(at url: URL) throws {
    let db = try openGatedRawConnection(url.path)
    defer { sqlite3_close(db) }
    try #require(sqlite3_exec(db, "PRAGMA journal_mode=WAL", nil, nil, nil) == SQLITE_OK)

    let statements: [String] = [
        """
        CREATE TABLE "_storagekit_migrations" (
          "kit_id" TEXT NOT NULL,
          "version" INTEGER NOT NULL,
          "applied_at" TEXT NOT NULL,
          PRIMARY KEY ("kit_id")
        )
        """,
        "INSERT INTO \"_storagekit_migrations\" (\"kit_id\", \"version\", \"applied_at\") VALUES ('ObserverSink', 3, '2026-01-01T00:00:00Z')",
        """
        CREATE TABLE "metric_samples" (
          "row_id" TEXT NOT NULL,
          "name" TEXT NOT NULL,
          "value" REAL NOT NULL,
          "tags" TEXT NOT NULL,
          "ts" TEXT NOT NULL,
          "dropbox_id" TEXT NOT NULL,
          PRIMARY KEY ("row_id")
        )
        """,
        """
        CREATE TABLE "event_samples" (
          "row_id" TEXT NOT NULL,
          "kind" TEXT NOT NULL,
          "noun_type" INTEGER NOT NULL,
          "estate_row_id" TEXT NOT NULL,
          "estate" TEXT NOT NULL,
          "ts" TEXT NOT NULL,
          "dropbox_id" TEXT NOT NULL,
          PRIMARY KEY ("row_id")
        )
        """,
        """
        CREATE TABLE "control" (
          "key" TEXT NOT NULL,
          "value" TEXT NOT NULL,
          PRIMARY KEY ("key")
        )
        """,
        """
        CREATE TABLE "topology_snapshots" (
          "estate" TEXT NOT NULL,
          "generated_at" TEXT NOT NULL,
          "payload" TEXT NOT NULL,
          "topology_fingerprint" TEXT,
          PRIMARY KEY ("estate")
        )
        """,
        "CREATE INDEX \"idx_metric_samples_ts\" ON \"metric_samples\" (\"ts\")",
        "CREATE INDEX \"idx_event_samples_ts\" ON \"event_samples\" (\"ts\")",
    ]

    for sql in statements {
        var errmsg: UnsafeMutablePointer<CChar>?
        let rc = sqlite3_exec(db, sql, nil, nil, &errmsg)
        if rc != SQLITE_OK {
            let msg = errmsg.map { String(cString: $0) } ?? "rc=\(rc)"
            sqlite3_free(errmsg)
            throw StatsStoreTestError.seedFailed("DDL failed: \(msg) — \(sql.prefix(60))")
        }
    }
}
