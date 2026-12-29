// DepthInstaller+PluginDirectory.swift
//
// Where a host's plugin package lives, and which hosts already have one.

import Foundation

extension DepthInstaller {
    /// The plugin-depth install directory for `host` (parent of the skill's
    /// `skills/` dir, `+ "mootx01-plugin"`), without checking existence.
    /// Exposed so callers outside this file (e.g. `mootx01 upgrade`) can
    /// check whether a plugin was already materialized for this host, to
    /// decide whether to rematerialize it after a binary swap. An upgrade alone
    /// does not touch this directory or Claude Code's plugin cache unless
    /// something explicitly requests convergence.
    public static func pluginInstallDirectory(host: InstallMapHost, homeDirectory: URL) -> URL {
        let skillDest = expandTilde(host.skillUserPath, homeDirectory: homeDirectory)
        let root = skillDest
            .deletingLastPathComponent()  // mootx01-memory/
            .deletingLastPathComponent()  // skills/
            .deletingLastPathComponent()  // host plugin root
        // `~/.agents` is the agent-neutral skills root more than one host reads
        // (Codex and GitHub Copilot). A package directory shared there
        // is overwritten by whichever host materializes last, so hosts on that
        // root get their own directory, named by host id; every host with a
        // root of its own keeps the plain name.
        let name = root.lastPathComponent == ".agents" ? "mootx01-plugin-\(host.id)" : "mootx01-plugin"
        return root.appendingPathComponent(name, isDirectory: true)
    }

    /// Every plugin-capable host that ALREADY has a plugin directory on disk
    /// for `homeDirectory` — the gating logic behind the install routine's
    /// plugin step, which `mootx01 install` and `mootx01 upgrade` both run
    /// (plugin-owned MCP connections: without it an upgrade would never touch
    /// `~/.claude/mootx01-plugin`, stranding the package and, for Claude Code,
    /// its plugin cache).
    ///
    /// Lives here so the gate — CONVERGE
    /// existing installs, never CREATE a new one for a host that never had
    /// one — is directly unit-testable from `MootInstallerCoreTests` without
    /// needing the `mootx01` executable target's test seam.
    /// `InstallConvergence.convergePluginPackages` calls this, then loops the
    /// result through `apply(depth: .plugin, ...)` and prints
    /// its own per-host CLI output — that print/apply loop is left in the
    /// executable target because it is not itself logic worth testing (it is
    /// a straight iteration + one `apply` call already covered by
    /// `plugin_depth_installs_package`-shaped tests elsewhere).
    ///
    /// - Parameter homeDirectory: user's home (for plugin-directory resolution).
    /// - Returns: the plugin-capable hosts whose plugin directory already
    ///   exists, in `InstallBundle.embedded.hosts` iteration order.
    public static func hostsWithExistingPluginDirectory(homeDirectory: URL) -> [InstallMapHost] {
        InstallBundle.embedded.hosts.values
            .filter { host in
                host.supportsPlugin
                    && FileManager.default.fileExists(
                        atPath: pluginInstallDirectory(host: host, homeDirectory: homeDirectory).path)
            }
    }
}
