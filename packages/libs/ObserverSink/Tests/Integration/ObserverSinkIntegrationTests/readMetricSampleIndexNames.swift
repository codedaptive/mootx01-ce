import Foundation
import SQLCipher

func readMetricSampleIndexNames(at url: URL) throws -> Set<String> {
    let db = try openGatedRawConnection(url.path)
    defer { sqlite3_close(db) }
    var stmt: OpaquePointer?
    defer { sqlite3_finalize(stmt) }
    let sql = """
        SELECT name FROM sqlite_master
        WHERE type = 'index' AND tbl_name = 'metric_samples'
          AND name NOT GLOB 'sqlite_autoindex_*'
        """
    guard sqlite3_prepare_v2(db, sql, -1, &stmt, nil) == SQLITE_OK else {
        throw StatsStoreTestError.seedFailed("metric_samples index query failed to prepare")
    }
    var names: Set<String> = []
    while sqlite3_step(stmt) == SQLITE_ROW {
        if let text = sqlite3_column_text(stmt, 0) {
            names.insert(String(cString: text))
        }
    }
    return names
}
