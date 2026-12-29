import Foundation
import SQLCipher

func seedV4Database(at url: URL) throws {
    try seedV3Database(at: url)

    let db = try openGatedRawConnection(url.path)
    defer { sqlite3_close(db) }

    let statements: [String] = [
        "UPDATE \"_storagekit_migrations\" SET version = 4, applied_at = '2026-01-02T00:00:00Z' WHERE kit_id = 'ObserverSink'",
        "CREATE INDEX \"idx_metric_samples_dropbox_id\" ON \"metric_samples\" (\"dropbox_id\")",
    ]
    for sql in statements {
        var errmsg: UnsafeMutablePointer<CChar>?
        let rc = sqlite3_exec(db, sql, nil, nil, &errmsg)
        if rc != SQLITE_OK {
            let msg = errmsg.map { String(cString: $0) } ?? "rc=\(rc)"
            sqlite3_free(errmsg)
            throw StatsStoreTestError.seedFailed("v4 seed DDL failed: \(msg) — \(sql.prefix(60))")
        }
    }
}
