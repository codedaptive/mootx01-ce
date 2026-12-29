import Foundation
import SQLCipher
import Testing

func upgradeTestURL() throws -> URL {
    let directory = FileManager.default.temporaryDirectory
        .appendingPathComponent("observer-upgrade-\(UUID().uuidString)", isDirectory: true)
    try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
    return directory.appendingPathComponent("stats.sqlite")
}

func prepareCurrentUpgradeFixture(at url: URL, controlTablePresent: Bool) throws {
    let db = try openGatedRawConnection(url.path)
    defer { sqlite3_close(db) }
    let sql = controlTablePresent
        ? "UPDATE control SET value = '0' WHERE key = 'monitoring'"
        : "DROP TABLE control"
    try #require(sqlite3_exec(db, sql, nil, nil, nil) == SQLITE_OK)
}

func refuseLedgerStamp(at url: URL) throws {
    let db = try openGatedRawConnection(url.path)
    defer { sqlite3_close(db) }
    try #require(sqlite3_exec(db, """
        CREATE TRIGGER fail_stamp_u BEFORE UPDATE ON _storagekit_migrations
        WHEN NEW.kit_id = 'ObserverSink' BEGIN SELECT RAISE(ABORT, 'stamp refused'); END;
        CREATE TRIGGER fail_stamp_i BEFORE INSERT ON _storagekit_migrations
        WHEN NEW.kit_id = 'ObserverSink' BEGIN SELECT RAISE(ABORT, 'stamp refused'); END;
        """, nil, nil, nil) == SQLITE_OK)
}
