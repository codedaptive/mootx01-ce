// EnableCommand+CodexMemory.swift
//
// `mootx01 enable codex-memory`: the daemon check, consent, native-memory snapshot and saved configuration.

import ArgumentParser
import Foundation
import GeniusLocusKit
import MootInstallerCore

extension EnableCommand {
    // MARK: - codex-memory enable

    func enableCodexMemory() async throws {
        guard let selectedMode = CodexMemoryMode(rawValue: mode) else {
            print("Invalid --mode: \(mode). Use augment or moot-only.")
            throw ExitCode.failure
        }
        let home = FileManager.default.homeDirectoryForCurrentUser
        let env = ProcessInfo.processInfo.environment
        let port = MootPaths.resolvedResidentPort(dataDir: EstateCatalog.configurationDirectory)
        guard await LiveDaemonClient(port: port).ping() else {
            print("  ✗ MOOTx01 daemon not reachable at port \(port); refusing to enable Codex memory.")
            throw ExitCode.failure
        }

        let configURL = CodexMemoryPaths.codexConfig(homeDirectory: home, environment: env)
        var codexText = (try? String(contentsOf: configURL, encoding: .utf8)) ?? ""
        let previous = CodexMemoryStore.load(homeDirectory: home)

        if !yes {
            print("""

            Codex Memory will enable MOOTx01 lifecycle hooks with private per-session state.
            It never reads Codex transcripts or edits generated files under ~/.codex/memories.
            Mode: \(selectedMode.rawValue)
            Automatic recall: \(automaticRecall ? "enabled (bounded and visible)" : "disabled")
            \(selectedMode == .mootOnly ? "Codex native memory generation/use will be disabled after a config backup." : "Codex native memory settings will be left unchanged.")

            Proceed? [y/N]
            """, terminator: "")
            guard PromptAnswer(yesNo: readLine() ?? "") == .yes else {
                print("Aborted.")
                throw ExitCode.failure
            }
        }

        // Restore only the keys changed by an earlier moot-only enable before
        // switching modes. Never restore the whole file over later user edits.
        if previous?.mode == .mootOnly,
           let snapshot = previous?.nativeMemorySnapshot,
           selectedMode == .augment {
            codexText = CodexNativeMemorySettings.restore(snapshot, in: codexText)
            try writeCodexConfig(codexText, to: configURL)
        }

        var snapshot: [String: CodexPriorSetting]?
        var backupPath: String?
        if selectedMode == .mootOnly {
            snapshot = previous?.mode == .mootOnly
                ? previous?.nativeMemorySnapshot
                : CodexNativeMemorySettings.snapshot(in: codexText)
            if FileManager.default.fileExists(atPath: configURL.path) {
                let formatter = DateFormatter()
                formatter.dateFormat = "yyyyMMdd-HHmmss"
                formatter.locale = Locale(identifier: "en_US_POSIX")
                let backup = configURL.deletingLastPathComponent().appendingPathComponent(
                    "config.toml.mootx01-memory-bak-\(formatter.string(from: Date()))")
                if !FileManager.default.fileExists(atPath: backup.path) {
                    try FileManager.default.copyItem(at: configURL, to: backup)
                }
                backupPath = backup.path
            }
            codexText = CodexNativeMemorySettings.disableNativeMemories(in: codexText)
            try writeCodexConfig(codexText, to: configURL)
        }

        let configuration = CodexMemoryConfiguration(
            mode: selectedMode,
            automaticRecall: automaticRecall,
            nativeMemorySnapshot: snapshot,
            codexConfigBackupPath: backupPath ?? previous?.codexConfigBackupPath
        )
        try CodexMemoryStore.save(configuration, homeDirectory: home)
        print("  ✓ Codex Memory enabled in \(selectedMode.rawValue) mode")
        print("  ✓ automatic recall \(automaticRecall ? "enabled" : "disabled")")
        if selectedMode == .augment {
            print("  · Codex native memories left unchanged")
        } else {
            print("  ✓ Codex native memory generation/use disabled with reversible key-level snapshot")
        }
        print("  · Run `mootx01 install --target codex --mode plugin` to refresh plugin hooks and deduplicate MCP ownership.")
    }

    private func writeCodexConfig(_ text: String, to url: URL) throws {
        try CodexConfigWriter.write(text, to: url)
    }
}
