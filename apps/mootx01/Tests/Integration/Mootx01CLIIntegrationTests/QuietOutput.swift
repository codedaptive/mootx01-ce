import Testing
@testable import MootInstallerCore
@testable import mootx01

struct QuietOutput: SuiteTrait, TestTrait, TestScoping {
    var isRecursive: Bool { true }

    func provideScope(
        for test: Test, testCase: Test.Case?, performing function: @Sendable () async throws -> Void
    ) async throws {
        guard testCase != nil else { return try await function() }
        let writer = Mootx01Output.Writer(standardOutput: { _ in }, standardError: { _ in })
        try await Mootx01Output.$writer.withValue(writer) {
            try await ResidentDaemonQuiesce.$emit.withValue({ _ in }) {
                try await function()
            }
        }
    }
}
