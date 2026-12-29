import Foundation
import Testing
import CorpusKitTestSupport

/// Each `.scratchDirectory` scope supplies its own directory under the system
/// temporary directory, keeping parallel tests isolated.
@Suite("TestScratch scope")
struct TestScratchTests {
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
