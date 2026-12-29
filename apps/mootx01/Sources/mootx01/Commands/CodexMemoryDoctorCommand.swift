// CodexMemoryDoctorCommand.swift
//
// `mootx01 codex-memory doctor`: report Codex/MOOT ownership, memory, Chronicle and estate posture.

import ArgumentParser
import Foundation
import GeniusLocusKit
import MootInstallerCore
import MootEstateOpen

struct CodexMemoryDoctorCommand: ParsableCommand {
    static let configuration = CommandConfiguration(
        commandName: "doctor",
        abstract: "Report Codex/MOOT ownership, memory, Chronicle, and estate posture."
    )

    func run() throws {
        let home = FileManager.default.homeDirectoryForCurrentUser
        let env = ProcessInfo.processInfo.environment
        let configURL = CodexMemoryPaths.codexConfig(homeDirectory: home, environment: env)
        let codexText = (try? String(contentsOf: configURL, encoding: .utf8)) ?? ""
        let feature = CodexMemoryStore.load(homeDirectory: home)
        let pluginEnabled = PluginDetector.isCodexPluginEnabled(
            pluginID: "mootx01@mootx01", homeDirectory: home)
        let pluginVersion = PluginDetector.codexInstalledVersion(homeDirectory: home)
        let codexClient = MCPClients.supported.first { $0.id == "codex" }
        let direct = codexClient?.wired(homeDirectory: home) == true

        print("mootx01 codex-memory doctor")
        print("─────────────────────────────────")
        print("Binary: \(Mootx01.currentVersion)")
        print("Codex plugin: \(pluginEnabled ? "enabled" : "not enabled")\(pluginVersion.map { " (\($0))" } ?? "")")
        if let pluginVersion, pluginVersion != Mootx01.currentVersion {
            print("Version skew: ⚠ binary \(Mootx01.currentVersion), Codex plugin \(pluginVersion)")
        } else if pluginVersion != nil {
            print("Version skew: none")
        }
        if pluginEnabled && direct {
            print("MCP ownership: ⚠ duplicate plugin + direct [mcp_servers.mootx01]")
            print("  Run `mootx01 install --target codex --mode plugin` to remove an installer-owned default duplicate.")
        } else if pluginEnabled {
            print("MCP ownership: plugin-owned")
        } else if direct {
            print("MCP ownership: direct config")
        } else {
            print("MCP ownership: not wired")
        }
        if let feature, feature.enabled {
            print("Codex memory mode: \(feature.mode.rawValue)")
            print("Automatic recall: \(feature.automaticRecall ? "enabled (limit \(feature.recallLimit), \(feature.recallCharacterBudget) chars)" : "disabled")")
            if let backup = feature.codexConfigBackupPath { print("Codex config backup: \(backup)") }
        } else {
            print("Codex memory mode: disabled")
        }
        for dotted in CodexNativeMemorySettings.managedKeys {
            let parts = dotted.split(separator: ".", maxSplits: 1).map(String.init)
            print("Native \(dotted): \(CodexNativeMemorySettings.value(in: codexText, table: parts[0], key: parts[1]) ?? "default")")
        }
        let chronicle = CodexMemoryPaths.chronicleRoot(homeDirectory: home, environment: env)
        let count = CodexChronicleImporter.markdownFiles(root: chronicle).count
        print("Chronicle: \(FileManager.default.fileExists(atPath: chronicle.path) ? "available (\(count) Markdown file(s))" : "not present")")
        print("Chronicle policy: generated Markdown only; no screenshots; import is consent-gated and read-only toward CODEX_HOME")

        // The active estate's file, from the catalog; an unreadable catalog
        // reports the posture as absent rather than failing the status print.
        let estate = try? EstateOpen.catalog(selecting: nil).active.databaseURL
        let posture = estate.map { EstateOpenPosture.fileState(at: $0) } ?? .absent
        let postureText = Self.postureText(for: posture)
        print("Estate at rest: \(postureText)")
        let backups = (estate.flatMap { try? FileManager.default.contentsOfDirectory(
            at: $0.deletingLastPathComponent(), includingPropertiesForKeys: nil) } ?? [])
            .filter { $0.lastPathComponent.contains("backup") || $0.lastPathComponent.contains(".bak") }
        print("Estate backups detected: \(backups.count)")
    }

    /// The "Estate at rest" text the doctor prints for an estate file in `state`.
    static func postureText(for state: EstateOpenPosture.FileState) -> String {
        switch state {
        case .absent: return "absent"
        case .empty: return "empty (opens as a new estate)"
        case .plaintext: return "plaintext (migration recommended)"
        case .ciphertext: return "encrypted/ciphertext"
        }
    }
}
