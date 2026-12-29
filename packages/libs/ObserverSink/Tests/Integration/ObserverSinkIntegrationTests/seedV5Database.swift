import Foundation
import SQLCipher

func seedV5Database(at url: URL) throws {
    try seedV4Database(at: url)

    let db = try openGatedRawConnection(url.path)
    defer { sqlite3_close(db) }

    let statements: [String] = [
        "UPDATE \"_storagekit_migrations\" SET version = 5, applied_at = '2026-01-03T00:00:00Z' WHERE kit_id = 'ObserverSink'",
        "DROP INDEX \"idx_metric_samples_dropbox_id\"",
        "CREATE INDEX \"idx_metric_samples_dropbox_name_ts\" ON \"metric_samples\" (\"dropbox_id\", \"name\", \"ts\")",
    ]
    for sql in statements {
        var errmsg: UnsafeMutablePointer<CChar>?
        let rc = sqlite3_exec(db, sql, nil, nil, &errmsg)
        if rc != SQLITE_OK {
            let msg = errmsg.map { String(cString: $0) } ?? "rc=\(rc)"
            sqlite3_free(errmsg)
            throw StatsStoreTestError.seedFailed("v5 seed DDL failed: \(msg) — \(sql.prefix(60))")
        }
    }
}
