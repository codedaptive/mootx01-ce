// PersistenceScratchDirectoryTrait.swift

import Foundation
import Testing

/// Gives each test case a scratch directory of its own and removes it when the
/// case ends, passed or failed. Applied to a suite it reaches every test in it.
public struct PersistenceScratchDirectoryTrait: TestTrait, SuiteTrait, TestScoping {
    /// Applied to a suite, the scope wraps each test case in it.
    public var isRecursive: Bool { true }

    /// The trait carries no state.
    public init() {}

    /// Make the case's directory, run the case with it in
    /// `PersistenceScratchDirectory.current`, and remove it on every path.
    public func provideScope(
        for test: Test,
        testCase: Test.Case?,
        performing function: @Sendable () async throws -> Void
    ) async throws {
        guard testCase != nil else {
            try await function()
            return
        }
        let dir = FileManager.default.temporaryDirectory
            .appendingPathComponent("pk-test-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: dir) }
        try await PersistenceScratchDirectory.$current.withValue(dir) {
            try await function()
        }
    }
}
