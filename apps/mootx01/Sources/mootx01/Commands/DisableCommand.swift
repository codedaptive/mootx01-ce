import ArgumentParser
import Foundation
import GeniusLocusKit
import MootInstallerCore

struct DisableCommand: AsyncParsableCommand {
    static let configuration = CommandConfiguration(
        commandName: "disable",
        abstract: "Disable an optional feature on the mootx01 daemon.",
        discussion: """
        Available features:
          memory-tool      Anthropic memory_20250818 adapter — governed /memories backend
          harness-memory   Harness Memory Mode — routes Claude Code memories into the estate
          codex-memory     Codex lifecycle integration and native-memory posture
        """
    )

    @Argument(help: "Feature to disable (memory-tool, harness-memory, or codex-memory).")
    var feature: String

    @Flag(name: [.short, .long], help: "Skip interactive prompts.")
    var yes: Bool = false

    @Flag(name: .customLong("restore-all"),
          help: "Restore ALL estate memories back to disk without per-project prompts.")
    var restoreAll: Bool = false

    @Flag(name: .customLong("no-restore"),
          help: "Skip the restore offer entirely on disable.")
    var noRestore: Bool = false

    static let restorePairConflict = "Error: '--restore-all' and '--no-restore' are mutually exclusive."

    mutating func validate() throws {
        if restoreAll && noRestore {
            Logging.stderr.log(Self.restorePairConflict)
            throw ExitCode(64)
        }
    }

    func run() async throws {
        switch feature {
        case "memory-tool":
            try await toggleFeature(envVar: "MOOTX01_MEMORY_TOOL", value: "0", label: "memory tool")

        case "harness-memory":
            try await disableHarnessMemory()

        case "codex-memory":
            try disableCodexMemory()

        default:
            print("Unknown feature: \(feature)")
            print("Available features: memory-tool, harness-memory, codex-memory")
            throw ExitCode.failure
        }
    }
}
