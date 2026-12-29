// ScratchDirectoryTrait.swift: one scratch directory per test case.

import Foundation
import Testing

/// Gives each test case its own scratch directory and removes it afterwards,
/// whether the test passes, records a failure, or throws. Applied to a suite
/// it reaches every test in it (`isRecursive`), one directory per test case.
struct ScratchDirectoryTrait: SuiteTrait, TestTrait, TestScoping {
    var isRecursive: Bool { true }

    func provideScope(
        for test: Test,
        testCase: Test.Case?,
        performing function: @Sendable () async throws -> Void
    ) async throws {
        let dir = try ScratchDirectory.make()
        defer { try? FileManager.default.removeItem(at: dir) }
        try await ScratchDirectory.$current.withValue(dir) {
            try await function()
        }
    }
}
