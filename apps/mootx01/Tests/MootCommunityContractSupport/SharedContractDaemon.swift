import Foundation
import Testing

/// One daemon for read-only contract tests; each caller authenticates its own session.
actor SharedContractDaemon {
    static let shared = SharedContractDaemon()

    private var startup: Task<(harness: ContractDaemonHarness, directory: URL), any Error>?

    /// Starts once, publishing the harness only after its descriptor is loaded.
    func harness(binary: URL) async throws -> ContractDaemonHarness {
        if let startup { return try await startup.value.harness }
        let task = Task {
            let directory = FileManager.default.temporaryDirectory
                .appendingPathComponent("moot-contract-\(UUID())", isDirectory: true)
            try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
            let harness = ContractDaemonHarness(daemonBinary: binary, estateDir: directory)
            do {
                try harness.start()
            } catch {
                harness.stop()
                try? FileManager.default.removeItem(at: directory)
                throw error
            }
            return (harness: harness, directory: directory)
        }
        startup = task
        return try await task.value.harness
    }

    /// Stops the shared process and removes its scratch estate, even after a failed start.
    func stop() async {
        guard let startup else { return }
        if let started = try? await startup.value {
            started.harness.stop()
            try? FileManager.default.removeItem(at: started.directory)
        }
        self.startup = nil
    }
}

/// Stops the read-only daemon when the enclosing suite finishes, on every outcome.
struct SharedContractDaemonTrait: SuiteTrait, TestScoping {
    var isRecursive: Bool { false }

    func provideScope(
        for test: Test,
        testCase: Test.Case?,
        performing function: @Sendable () async throws -> Void
    ) async throws {
        guard testCase == nil else {
            try await function()
            return
        }
        do {
            try await function()
        } catch {
            await SharedContractDaemon.shared.stop()
            throw error
        }
        await SharedContractDaemon.shared.stop()
    }
}

extension Trait where Self == SharedContractDaemonTrait {
    /// Shares a daemon among the suite's read-only tests and stops it at suite exit.
    static var sharedContractDaemon: Self { Self() }
}
