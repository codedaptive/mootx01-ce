import Foundation
import Testing

// Gate for `ScratchDirectoryTrait`. The trait removes a test's scratch
// directory when the body returns, records a failure, or throws. Deleting the
// `defer` that removes it leaves the throw path's directory behind, and this
// test turns red.

@Suite("Scratch directory trait")
struct ScratchDirectoryTraitTests {

    private struct ProbeFailure: Error {}

    /// Carries the scratch directory out of the scoped body. The body is
    /// `@Sendable`, so the record is a locked reference type.
    private final class Record: @unchecked Sendable {
        private let lock = NSLock()
        private var stored: URL?

        func set(_ url: URL) { lock.withLock { stored = url } }
        var url: URL? { lock.withLock { stored } }
    }

    @Test("a scoped body that throws still has its scratch directory removed")
    func directoryRemovedWhenBodyThrows() async throws {
        let test = try #require(Test.current)
        let record = Record()
        var threw = false
        do {
            try await ScratchDirectoryTrait().provideScope(
                for: test,
                testCase: Test.Case.current,
                performing: {
                    let dir = try #require(ScratchDirectory.current)
                    record.set(dir)
                    try Data("left behind".utf8).write(to: dir.appendingPathComponent("probe.txt"))
                    throw ProbeFailure()
                })
        } catch is ProbeFailure {
            threw = true
        }
        #expect(threw, "the probe body must throw so the trait's exit path runs")
        let dir = try #require(record.url, "the scoped body must publish its scratch directory")
        #expect(!FileManager.default.fileExists(atPath: dir.path),
                "the scratch directory survived a throwing body")
    }
}
