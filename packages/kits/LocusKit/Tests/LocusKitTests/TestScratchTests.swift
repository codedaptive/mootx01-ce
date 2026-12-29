import Foundation
import Testing

/// The `.scratchDirectory` scope removes the test case's directory, with the
/// files inside it, whether the body returns or throws. Each test drives the
/// trait's scope directly around a probe body and checks the directory after.
@Suite("TestScratch scope")
struct TestScratchTests {
    private struct Probe: Error {}

    /// Holds the directory the probe body saw, across the `@Sendable` body.
    private final class Seen: @unchecked Sendable {
        private let lock = NSLock()
        private var url: URL?
        func set(_ value: URL) { lock.withLock { url = value } }
        func get() -> URL? { lock.withLock { url } }
    }

    /// Runs `body` inside a fresh scope and returns the directory it used.
    private func runScoped(
        _ seen: Seen,
        _ body: @escaping @Sendable () throws -> Void
    ) async throws {
        let test = try #require(Test.current)
        let testCase = try #require(Test.Case.current)
        try await ScratchDirectoryTrait().provideScope(for: test, testCase: testCase) {
            let dir = TestScratch.directory
            try Data("estate".utf8).write(to: dir.appendingPathComponent("estate.sqlite3"))
            #expect(FileManager.default.fileExists(atPath: dir.path))
            seen.set(dir)
            try body()
        }
    }

    @Test("the directory is removed when the body throws")
    func removedOnThrow() async throws {
        let seen = Seen()
        await #expect(throws: Probe.self) {
            try await runScoped(seen) { throw Probe() }
        }
        let dir = try #require(seen.get())
        #expect(!FileManager.default.fileExists(atPath: dir.path))
    }

    @Test("the directory is removed when the body returns")
    func removedOnReturn() async throws {
        let seen = Seen()
        try await runScoped(seen) {}
        let dir = try #require(seen.get())
        #expect(!FileManager.default.fileExists(atPath: dir.path))
    }

    @Test("each scope gets its own directory under the system temp directory")
    func distinctPerScope() async throws {
        let first = Seen(), second = Seen()
        try await runScoped(first) {}
        try await runScoped(second) {}
        let a = try #require(first.get()), b = try #require(second.get())
        #expect(a != b)
        #expect(a.deletingLastPathComponent().standardizedFileURL
            == FileManager.default.temporaryDirectory.standardizedFileURL)
    }
}
