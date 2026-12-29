// DepthInstaller+InstallPlugin.swift
//
// Mode 3: materialises the host's pre-generated package tree.

import Foundation

extension DepthInstaller {
    /// Mode 3: materialise the host's pre-generated package tree from the
    /// embedded bundle into the host's plugin root (the parent of the skill's
    /// `skills/` dir). The package's own SKILL.md is byte-identical to Mode 2's.
    ///
    /// When `vaultOff` is true, every command/stdio-shaped MCP entry in the
    /// package (the proxy-bridge fallback for hosts whose schema cannot
    /// express HTTP — see `injectVaultEnv`) has `env.MOOTX01_VAULT=0`
    /// injected after the binary-path rewrite. HTTP-shaped entries, skills
    /// files, and plugin-metadata files (plugin.json without an mcpServers
    /// block) are written verbatim.
    ///
    /// Claude Code loads plugins from a cache snapshot. After materializing
    /// the package, this also refreshes
    /// Claude Code's own plugin cache if it was already installed — see
    /// `refreshStrandedPluginCache`.
    static func installPlugin(
        host: InstallMapHost,
        homeDirectory: URL,
        binaryPath: String,
        vaultOff: Bool,
        preserveRecordedPluginDisable: Bool,
        claudeCLIRunner: ClaudeCLIRunning
    ) throws -> DepthOutcome {
        let files = InstallBundle.embedded.packageFiles(forHostID: host.id)
        guard !files.isEmpty else {
            // No embedded package for this host — fall back to skills.
            let outcome = try writeSkill(host: host, homeDirectory: homeDirectory)
            if case let .skills(path) = outcome {
                return .pluginFellBackToSkills(path: path, reason: "no embedded package for host; wrote skill only")
            }
            return outcome
        }
        let dest = pluginInstallDirectory(host: host, homeDirectory: homeDirectory)
        // Back up an existing plugin directory, then replace it.
        if FileManager.default.fileExists(atPath: dest.path) {
            try Installer.backupExisting(at: dest)
            try FileManager.default.removeItem(at: dest)
        }
        try FileManager.default.createDirectory(at: dest, withIntermediateDirectories: true)
        for (rel, contents) in files {
            let fileURL = dest.appendingPathComponent(rel)
            try FileManager.default.createDirectory(
                at: fileURL.deletingLastPathComponent(), withIntermediateDirectories: true)
            // 1. Rewrite the bare "mootx01" command placeholder to the
            //    installed path — live only for hosts whose package still
            //    carries a `command` entry (the proxy-bridge fallback;
            //    currently none of the manifestBundle hosts reachable here,
            //    because all plugin-capable hosts now use HTTP entries — see
            //    rewriteBareMootCommand's own doc comment).
            // 2. When vault-off, inject MOOTX01_VAULT=0 into any
            //    command/stdio-shaped entry — HTTP entries are skipped (see
            //    injectVaultEnv): the resident daemon already carries the
            //    vault posture in its own launchd/systemd/Task-Scheduler
            //    environment, wired independently at daemon-registration
            //    time, and client-side env on an
            //    HTTP entry is inert — nothing reads it.
            var safeContents = rewriteBareMootCommand(in: contents, binaryPath: binaryPath)
            if vaultOff {
                safeContents = injectVaultEnv(in: safeContents, rel: rel)
            }
            try safeContents.write(to: fileURL, atomically: true, encoding: .utf8)
        }

        // Claude Code does NOT auto-discover a loose plugin directory — it only
        // loads plugins registered via a marketplace in settings. So write a
        // directory-marketplace manifest and register + enable it. Without this
        // the plugin files land but `/plugin` never lists or loads mootx01.
        // CodexPluginInstaller registers Codex after this materialization step.
        // This settings-file registration is Claude Code specific.
        if host.id == "claude-code" {
            try registerClaudeCodeMarketplace(
                pluginDir: dest,
                preserveRecordedPluginDisable: preserveRecordedPluginDisable)
            if let line = refreshStrandedPluginCache(
                homeDirectory: homeDirectory, claudeCLIRunner: claudeCLIRunner) {
                print(line)
            }
        }

        return .plugin(path: dest.path)
    }
}
