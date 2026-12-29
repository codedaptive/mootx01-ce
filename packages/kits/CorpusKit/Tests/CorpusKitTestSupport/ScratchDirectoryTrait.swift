import Foundation
import Testing

/// The `.scratchDirectory` trait: one scratch directory per test case,
/// removed when the case ends whatever its outcome.
public struct ScratchDirectoryTrait: SuiteTrait, TestTrait, TestScoping {
    /// On a suite, every test inside it (nested suites included) gets the trait.
    public var isRecursive: Bool { true }

    public init() {}

    public func provideScope(
        for test: Test,
        testCase: Test.Case?,
        performing function: @Sendable () async throws -> Void
    ) async throws {
        // The suite-level call carries no test case; each case below it
        // receives its own call and its own directory.
        guard testCase != nil else {
            try await function()
            return
        }
        let dir = FileManager.default.temporaryDirectory
            .appendingPathComponent("corpuskit-test-\(UUID().uuidString)", isDirectory: true)
        // `defer` runs on a normal return and on a throw; a failed `#expect`
        // returns normally, so every outcome removes the directory.
        defer { try? FileManager.default.removeItem(at: dir) }
        try await TestScratch.$scope.withValue(dir) {
            try await function()
        }
    }
}
