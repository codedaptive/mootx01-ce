// MootPaths.swift
//
// Install-side path constants: the installed binaries and symlinks, the
// client config files, the launchd labels and plists, the logs directory,
// and the resident daemon's port file. Pure path math over an injected home
// directory, so the logic is unit-testable without writing under the user's
// home.
//
// Estates are not located here. The estate catalog (GeniusLocusKit
// `EstateCatalog`) names every estate directory; the configuration
// directory it lives in is computed from the platform and is the `dataDir`
// the port-file and stats-store helpers in MootPaths+Daemon.swift take.
//
// MootPaths' members are grouped in MootPaths+Binaries, MootPaths+Manager and
// MootPaths+Daemon; DaemonBundle.swift holds the daemon-bundle constants.

import Foundation
import MootProductIdentity

public enum MootPaths {

    /// Default user-visible owner identifier stamped into the
    /// manifest at first-run. Surfaces in audit rows; the substrate
    /// only requires it be non-empty (LocusKit.Estate.create).
    public static let defaultOwnerIdentifier: String = "mootx01-user"

    /// URL of the Claude Code project-local MCP config file.
    ///
    /// Claude Code reads `.mcp.json` from the project root when a
    /// server is wired with `claude mcp add --local`. The installer
    /// writes to this path when `--local` is passed, scoping the MOOT
    /// server entry to the current project rather than the global
    /// `~/.claude.json`.
    ///
    /// - Parameter workingDirectory: the current working directory at install
    ///   time (i.e. `$PWD` when `mootx01 install` is run). Inject in tests;
    ///   pass `URL(fileURLWithPath: FileManager.default.currentDirectoryPath)`
    ///   in the executable.
    /// - Returns: `workingDirectory/.mcp.json`. Does not touch the filesystem.
    public static func localMCPConfigURL(workingDirectory: URL) -> URL {
        workingDirectory.appendingPathComponent(".mcp.json", isDirectory: false)
    }

    /// URL of the global Claude Code settings file.
    ///
    /// Claude Code persists per-tool approval state in
    /// `~/.claude/settings.json` under the `permissions.allow` key.
    /// The installer merges ARIA tool names into this file so users
    /// do not see per-tool approval prompts after a fresh install.
    ///
    /// - Parameter homeDirectory: the user's home directory. Inject in
    ///   tests; pass `FileManager.default.homeDirectoryForCurrentUser`
    ///   in the executable.
    /// - Returns: `homeDirectory/.claude/settings.json`. Does not touch
    ///   the filesystem.
    public static func globalClaudeSettingsURL(homeDirectory: URL) -> URL {
        homeDirectory
            .appendingPathComponent(".claude", isDirectory: true)
            .appendingPathComponent("settings.json", isDirectory: false)
    }

    /// URL of the project-local Claude Code settings file.
    ///
    /// When `--local` is used during install, Claude Code is wired to
    /// `.mcp.json` in the project root. The corresponding per-project
    /// settings file that receives ARIA tool approvals lives at
    /// `.claude/settings.json` in the same working directory.
    ///
    /// - Parameter workingDirectory: the directory in which `mootx01 install`
    ///   was run (i.e. `$PWD` at install time). Inject in tests;
    ///   pass `URL(fileURLWithPath: FileManager.default.currentDirectoryPath)`.
    /// - Returns: `workingDirectory/.claude/settings.json`. Does not
    ///   touch the filesystem.
    public static func localClaudeSettingsURL(workingDirectory: URL) -> URL {
        workingDirectory
            .appendingPathComponent(".claude", isDirectory: true)
            .appendingPathComponent("settings.json", isDirectory: false)
    }
}
