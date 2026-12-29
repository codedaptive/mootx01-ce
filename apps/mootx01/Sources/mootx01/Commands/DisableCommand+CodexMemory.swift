import ArgumentParser
import Foundation
import MootInstallerCore

extension DisableCommand {
    func disableCodexMemory() throws {
        let outcome: CodexMemoryDisable.Outcome
        do {
            outcome = try CodexMemoryDisable.run(
                homeDirectory: FileManager.default.homeDirectoryForCurrentUser,
                environment: ProcessInfo.processInfo.environment)
        } catch let failure as CodexMemoryDisable.Failure {
            print("  ✗ \(failure)")
            throw ExitCode.failure
        }
        for line in outcome.lines { print("  \(line)") }
    }
}
