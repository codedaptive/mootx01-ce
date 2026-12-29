// removeSQLiteFiles.swift
// Deletes a test's SQLite file and its sidecars, for the hydrate round-trip,
// close-storage, handle-access and SQLite provision suites.

import Foundation

/// Remove a SQLite file and its WAL/SHM sidecars.
func removeSQLiteFiles(at url: URL) {
    try? FileManager.default.removeItem(at: url)
    try? FileManager.default.removeItem(at: URL(fileURLWithPath: url.path + "-wal"))
    try? FileManager.default.removeItem(at: URL(fileURLWithPath: url.path + "-shm"))
}
