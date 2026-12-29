// cleanup.swift
// Removes a `tempEstateDir(prefix:)` directory, for the dreaming queue and signal
// queue suites.

import Foundation

/// Remove the temp directory and everything inside it.
func cleanup(dir: URL) {
    try? FileManager.default.removeItem(at: dir)
}
