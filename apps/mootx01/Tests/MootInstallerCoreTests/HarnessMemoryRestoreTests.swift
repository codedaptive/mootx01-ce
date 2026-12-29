// HarnessMemoryRestoreTests.swift
//
// The suite and the result filter its parts share. The tests live in
// HarnessMemoryRestoreTests+<behaviour>.swift beside this file.
//
// Part of the Harness Memory Mode tests; the family and its coverage are
// described in HarnessMemoryTestsSupport.swift.

import Testing
import Foundation
@testable import MootInstallerCore

// MARK: - HarnessMemoryRestore tests

@Suite("HarnessMemoryRestore")
struct HarnessMemoryRestoreTests {

    func restoredResults(_ results: [RestoreResult]) -> [RestoreResult] {
        results.filter { if case .restored = $0.outcome { return true }; return false }
    }
}
