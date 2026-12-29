import Foundation
import SQLCipher
import Testing

func seedV6Database(at url: URL, monitoring: String?, source: String?) throws {
    try seedV5Database(at: url)
    let db = try openGatedRawConnection(url.path)
    defer { sqlite3_close(db) }
    try #require(sqlite3_exec(db, """
        UPDATE _storagekit_migrations SET version = 6 WHERE kit_id = 'ObserverSink';
        CREATE INDEX idx_metric_samples_name_ts ON metric_samples (name, ts);
        """, nil, nil, nil) == SQLITE_OK)
    for (key, value) in [("monitoring", monitoring), ("monitoring_source", source)] {
        guard let value else { continue }
        try #require(sqlite3_exec(db, "INSERT INTO control (key, value) VALUES ('\(key)', '\(value)')", nil, nil, nil) == SQLITE_OK)
    }
}
