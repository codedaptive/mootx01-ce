// scratchURL.swift
// A unique SQLite file URL in the test's scratch directory, for the encoder
// activation and embedding-provider consumption suites.

import Foundation

/// Returns a unique scratch SQLite URL per call (UUID-suffixed), named
/// `<prefix>-<uuid>.sqlite3`. Pass the same URL to `sqliteStorageAt(_:)` when
/// a second connection to the same database is needed.
func scratchURL(prefix: String) -> URL {
    TestScratch.directory
        .appendingPathComponent("\(prefix)-\(UUID().uuidString).sqlite3")
}
