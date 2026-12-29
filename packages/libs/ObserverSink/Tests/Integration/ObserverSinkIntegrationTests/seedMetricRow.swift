import Foundation
import SQLCipher

func seedMetricRow(
    at url: URL,
    rowID: String,
    name: String,
    value: Double,
    ts: String,
    dropboxID: String
) throws {
    let db = try openGatedRawConnection(url.path)
    defer { sqlite3_close(db) }
    let sql = """
        INSERT INTO "metric_samples" ("row_id", "name", "value", "tags", "ts", "dropbox_id")
        VALUES ('\(rowID)', '\(name)', \(value), '{}', '\(ts)', '\(dropboxID)')
        """
    var errmsg: UnsafeMutablePointer<CChar>?
    let rc = sqlite3_exec(db, sql, nil, nil, &errmsg)
    if rc != SQLITE_OK {
        let msg = errmsg.map { String(cString: $0) } ?? "rc=\(rc)"
        sqlite3_free(errmsg)
        throw StatsStoreTestError.seedFailed("metric row insert failed: \(msg)")
    }
}
