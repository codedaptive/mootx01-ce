import ArgumentParser
import Foundation
import GeniusLocusKit
import MootInstallerCore

struct EnableCommand: AsyncParsableCommand {
    static let configuration = CommandConfiguration(
        commandName: "enable",
        abstract: "Enable an optional feature on the mootx01 daemon.",
        discussion: """
        Available features:
          memory-tool      Anthropic memory_20250818 adapter — governed /memories backend
          harness-memory   Harness Memory Mode — routes Claude Code memories into the estate
          codex-memory     Codex lifecycle integration (augment or moot-only)
        """
    )

    @Argument(help: "Feature to enable (memory-tool, harness-memory, or codex-memory).")
    var feature: String

    @Flag(name: [.short, .long], help: "Skip interactive consent prompts (for scripted installs).")
    var yes: Bool = false

    @Flag(name: .customLong("ingest-all"),
          help: "Ingest ALL existing project memories without per-project prompts (harness-memory only).")
    var ingestAll: Bool = false

    @Option(name: .long, help: "Codex memory mode: augment or moot-only (codex-memory only).")
    var mode: String = "augment"

    @Flag(name: .customLong("automatic-recall"),
          help: "Opt in to bounded UserPromptSubmit recall (codex-memory only).")
    var automaticRecall: Bool = false

    func run() async throws {
        switch feature {
        case "memory-tool":
            try await toggleFeature(envVar: "MOOTX01_MEMORY_TOOL", value: "1", label: "memory tool")

        case "harness-memory":
            let port = MootPaths.resolvedResidentPort(dataDir: EstateCatalog.configurationDirectory)
            try await Self.enableHarnessMemory(
                homeDirectory: FileManager.default.homeDirectoryForCurrentUser,
                port: port,
                daemon: LiveDaemonClient(port: port),
                yes: yes,
                ingestAll: ingestAll,
                readLine: { Swift.readLine() },
                write: { print($0, terminator: ""); fflush(stdout) },
                writeError: { Logging.stderr.log($0) }
            )

        case "codex-memory":
            try await enableCodexMemory()

        default:
            print("Unknown feature: \(feature)")
            print("Available features: memory-tool, harness-memory, codex-memory")
            throw ExitCode.failure
        }
    }
}
