import Foundation
import Testing

/// Per-test-case scratch space under the system temp directory.
///
/// A suite or test that writes to disk carries the `.scratchDirectory` trait.
/// The trait gives each test case its own directory and removes it, with
/// everything inside, when the test case ends: on pass, on a failed
/// expectation, and on a thrown error. SQLite files placed in it take their
/// `-wal` / `-shm` siblings, and the estate's `encode.drain.lease` beside
/// them, so no two test cases share a lease file. A test that closes and
/// reopens a path keeps it for the whole test case, because removal happens
/// only at the end.
///
/// This file is deliberately copied into each test target: SwiftPM test
/// targets cannot share sources without a separate support target.
enum TestScratch {
    /// The current test case's directory, bound by `ScratchDirectoryTrait`.
    @TaskLocal static var scope: URL?

    /// The current test case's scratch directory, created on first use.
    ///
    /// Outside a `.scratchDirectory` scope this records a test issue, so the
    /// missing trait fails the test rather than leaking silently, and returns
    /// a directory that nothing removes. A `Task.detached` body inherits no
    /// task-local value, so read the path before detaching and pass it in.
    static var directory: URL {
        let fm = FileManager.default
        guard let dir = scope else {
            Issue.record("TestScratch.directory used outside a .scratchDirectory scope; add the trait to the suite")
            let unscoped = fm.temporaryDirectory
                .appendingPathComponent("glk-unscoped-\(UUID().uuidString)", isDirectory: true)
            try? fm.createDirectory(at: unscoped, withIntermediateDirectories: true)
            return unscoped
        }
        try? fm.createDirectory(at: dir, withIntermediateDirectories: true)
        return dir
    }
}

/// The `.scratchDirectory` trait: one scratch directory per test case,
/// removed when the case ends whatever its outcome.
struct ScratchDirectoryTrait: SuiteTrait, TestTrait, TestScoping {
    /// On a suite, every test inside it (nested suites included) gets the trait.
    var isRecursive: Bool { true }

    func provideScope(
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
            .appendingPathComponent("glk-test-\(UUID().uuidString)", isDirectory: true)
        // `defer` runs on a normal return and on a throw; a failed `#expect`
        // returns normally, so every outcome removes the directory.
        defer { try? FileManager.default.removeItem(at: dir) }
        try await TestScratch.$scope.withValue(dir) {
            try await function()
        }
    }
}

extension Trait where Self == ScratchDirectoryTrait {
    /// One scratch directory per test case, removed when the case ends.
    static var scratchDirectory: Self { Self() }
}

let fixedNow = Date(timeIntervalSince1970: 1_790_000_000)
let fixedReferenceTime = Date(timeIntervalSince1970: 1_700_000_000)
let laterNow = Date(timeIntervalSince1970: 1_790_000_600)
