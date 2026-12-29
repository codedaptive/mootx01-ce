import ArgumentParser
import Foundation
import MootInstallerCore

extension UninstallCommand {
    static func restoresCodexMemory(target: String?, clientIDs: [String]) -> Bool {
        target == nil || clientIDs.contains("codex")
    }

    static func teardown(
        homeDirectory: URL,
        environment: [String: String],
        restoresCodexMemory: Bool,
        removesHarnessMemory: Bool,
        removal: () throws -> Void
    ) throws {
        if restoresCodexMemory {
            do {
                let outcome = try CodexMemoryDisable.run(homeDirectory: homeDirectory, environment: environment)
                for line in outcome.lines { print("  \(line)") }
            } catch let failure as CodexMemoryDisable.Failure {
                print("  ✗ \(failure); nothing was removed.")
                throw ExitCode.failure
            }
        }
        if removesHarnessMemory {
            do {
                if try HarnessMemoryUninstall.remove(homeDirectory: homeDirectory) {
                    print("  ✓ Removed harness-memory hook and settings.")
                }
            } catch let failure as HarnessMemoryUninstall.Failure {
                print(harnessMemoryFailureLine(failure))
                throw ExitCode.failure
            }
        }
        try removal()
    }

    static func harnessMemoryFailureLine(_ failure: HarnessMemoryUninstall.Failure) -> String {
        let done = (failure.settingsRestored ? ["~/.claude/settings.json restored"] : [])
            + (failure.hookRemoved ? ["hook removed"] : [])
        guard !done.isEmpty else { return "  ✗ harness-memory: \(failure); nothing was removed." }
        return "  ✗ harness-memory: \(failure); \(done.joined(separator: " and ")); nothing else was removed."
    }
}
