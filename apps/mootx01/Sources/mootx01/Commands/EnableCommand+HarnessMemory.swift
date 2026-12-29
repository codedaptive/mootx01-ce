import ArgumentParser
import Foundation
import GeniusLocusKit
import MootInstallerCore

extension EnableCommand {
    static func enableHarnessMemory(
        homeDirectory home: URL,
        port: Int,
        daemon: some DaemonClient,
        yes: Bool,
        ingestAll: Bool,
        readLine: () -> String?,
        write: (String) -> Void,
        writeError: (String) -> Void
    ) async throws {
        let settingsURL = MootPaths.globalClaudeSettingsURL(homeDirectory: home)
        let claudeMDURL = HarnessMemoryPaths.globalCLAUDEMDURL(homeDirectory: home)
        let hookURL = HarnessMemoryPaths.hookScriptURL(homeDirectory: home)

        guard await daemon.ping() else {
            writeError("  ✗ MOOTx01 daemon not reachable at port \(port).")
            writeError("  Run `mootx01 serve` or check that the daemon is installed and running.")
            writeError("  Harness Memory Mode without a reachable estate would leave the session")
            writeError("  with no memory at all — refusing to enable.")
            throw ExitCode.failure
        }

        let decision: HarnessMemoryEnableGate.Decision
        do {
            decision = try HarnessMemoryEnableGate.decide(
                readSettings: { try HarnessMemorySettings.readSettingsStrict(at: settingsURL) },
                summary: harnessMemorySummary(hookPath: hookURL.path),
                yes: yes,
                readLine: readLine,
                write: write
            )
        } catch let error as HarnessMemorySettingsParseError {
            writeError("Error: parse settings.json: \(error.detail)")
            throw ExitCode.failure
        }
        guard decision == .proceed else { return }

        let hadSettings = FileManager.default.fileExists(atPath: settingsURL.path)
        if try HarnessMemorySettings.enable(settingsURL: settingsURL, homeDirectory: home) {
            write(hadSettings
                ? "  ✓ ~/.claude/settings.json updated (backup written)\n"
                : "  ✓ ~/.claude/settings.json updated\n")
        } else {
            write("  · ~/.claude/settings.json already configured (no changes)\n")
        }

        try HarnessMemoryHook.install(at: hookURL, binaryPath: MootPaths.installedBinaryURL(homeDirectory: home).path)
        write("  ✓ hook installed: \(hookURL.path)\n")

        try HarnessMemoryCLAUDE.enable(at: claudeMDURL)
        write("  ✓ memory-governance block merged into ~/.claude/CLAUDE.md\n")

        write("  ✓ Harness Memory Mode enabled\n")
        write("\n")

        await runIngestOffer(homeDirectory: home, daemon: daemon, ingestAll: ingestAll, input: readLine, output: write)
    }
}
