// tempEstateDir.swift
// A fresh temporary directory for one SQLite estate, for the dreaming queue and
// signal queue suites.

import Foundation

/// Create a temporary directory named `<prefix>-<uuid>` (unique per call).
func tempEstateDir(prefix: String) -> URL {
    let base = URL(fileURLWithPath: NSTemporaryDirectory(), isDirectory: true)
    let dir = base.appendingPathComponent("\(prefix)-\(UUID().uuidString)", isDirectory: true)
    try? FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
    return dir
}
