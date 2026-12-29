import Foundation
import SQLCipher

func seedV2Database(at url: URL) throws {
    try seedV1Database(at: url)

    let db = try openGatedRawConnection(url.path)
    defer { sqlite3_close(db) }

    let statements: [String] = [
        "UPDATE \"_storagekit_migrations\" SET version = 2, applied_at = '2026-01-02T00:00:00Z' WHERE kit_id = 'ObserverSink'",
        """
        CREATE TABLE "topology_snapshots" (
          "estate" TEXT NOT NULL,
          "generated_at" TEXT NOT NULL,
          "payload" TEXT NOT NULL,
          PRIMARY KEY ("estate")
        )
        """,
    ]
    for sql in statements {
        var errmsg: UnsafeMutablePointer<CChar>?
        let rc = sqlite3_exec(db, sql, nil, nil, &errmsg)
        if rc != SQLITE_OK {
            let msg = errmsg.map { String(cString: $0) } ?? "rc=\(rc)"
            sqlite3_free(errmsg)
            throw StatsStoreTestError.seedFailed("v2 seed DDL failed: \(msg) — \(sql.prefix(60))")
        }
    }
}
