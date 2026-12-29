// MootManagerTestsSupport.swift
//
// The store path helper both halves of MootManagerTests use: the unit
// not-started test, which never opens the store, and the integration tests that
// start a manager on it.

import Foundation

/// A fresh temporary store path per test (so suites are independent).
func managerTempStoreURL() -> URL {
    let tmp = FileManager.default.temporaryDirectory
        .appendingPathComponent("moot-mgr-test-\(UUID().uuidString)", isDirectory: true)
    return tmp.appendingPathComponent("stats.sqlite", isDirectory: false)
}
