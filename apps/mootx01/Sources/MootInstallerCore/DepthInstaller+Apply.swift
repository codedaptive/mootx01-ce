// DepthInstaller+Apply.swift
//
// Applies the requested depth to one client.

import Foundation

extension DepthInstaller {
    /// Apply the requested depth to one client. `server` is a no-op here (the
    /// MCP wiring already happened in the caller's Mode-1 path); `skills` and
    /// `plugin` add the skill/package payload. Backs up any existing file first
    /// (§4.2 discipline). Returns what was actually achieved.
    ///
    /// - Parameters:
    ///   - clientID: the installer client id (e.g. "claude-code").
    ///   - depth: the requested global depth.
    ///   - homeDirectory: user's home (for ~ expansion).
    ///   - binaryPath: absolute path of the placed binary, rewritten into MCP configs.
    ///   - vaultOff: when `true`, `MOOTX01_VAULT=0` is injected into the env
    ///     block of any command/stdio-shaped MCP server entry written by the
    ///     plugin installer (a host whose schema cannot express HTTP and
    ///     falls back to the proxy bridge — see `injectVaultEnv`). HTTP-shaped
    ///     entries are never touched: the resident daemon is the actual MCP
    ///     server for those, its own launchd/systemd/Task-Scheduler
    ///     environment already carries `MOOTX01_VAULT` (wired at daemon
    ///     registration time, independent of this function), and client-side
    ///     env on an HTTP entry is inert — nothing reads it. Defaults to
    ///     `false` (vault-on); absent `MOOTX01_VAULT` means vault-on per
    ///     the open 1.0 Vault posture.
    ///   - preserveRecordedPluginDisable: when `true`, an EXPLICIT
    ///     `enabledPlugins["mootx01@mootx01"] = false` already recorded in
    ///     `~/.claude/settings.json` is preserved rather than flipped back
    ///     to `true` during marketplace registration. `mootx01 upgrade`
    ///     passes `true` — a routine upgrade must honour a disable the user
    ///     deliberately recorded. The default `false`
    ///     keeps `mootx01 install`'s behavior: an explicit install run is
    ///     itself the user's decision to have the integration active, so it
    ///     (re-)enables. An ABSENT enabledPlugins entry is not a recorded
    ///     decision and enables under both settings.
    ///   - claudeCLIRunner: injectable seam for the `claude plugin update`
    ///     stranded-cache refresh. Defaults to the
    ///     real process-based runner; tests inject a fake.
    /// - Returns: the achieved `DepthOutcome`.
    /// - Throws: filesystem errors writing the skill file or package tree.
    @discardableResult
    public static func apply(
        clientID: String,
        depth: InstallDepth,
        homeDirectory: URL,
        binaryPath: String,
        vaultOff: Bool = false,
        preserveRecordedPluginDisable: Bool = false,
        claudeCLIRunner: ClaudeCLIRunning = ProcessClaudeCLIRunner()
    ) throws -> DepthOutcome {
        if depth == .server { return .server }

        // No matrix row → MCP-only client (claude-desktop, continue, kiro).
        guard let host = InstallBundle.embedded.host(forClientID: clientID) else {
            return .server
        }

        switch depth {
        case .server:
            return .server
        case .skills:
            return try writeSkill(host: host, homeDirectory: homeDirectory)
        case .plugin:
            if host.supportsPlugin {
                return try installPlugin(
                    host: host,
                    homeDirectory: homeDirectory,
                    binaryPath: binaryPath,
                    vaultOff: vaultOff,
                    preserveRecordedPluginDisable: preserveRecordedPluginDisable,
                    claudeCLIRunner: claudeCLIRunner
                )
            }
            // Ceiling: fall back to skills and report it (§4.4).
            let outcome = try writeSkill(host: host, homeDirectory: homeDirectory)
            if case let .skills(path) = outcome {
                return .pluginFellBackToSkills(path: path, reason: host.fallbackReason)
            }
            return outcome
        }
    }
}
