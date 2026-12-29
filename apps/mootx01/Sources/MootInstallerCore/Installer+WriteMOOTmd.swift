// Installer+WriteMOOTmd.swift
//
// Writes MOOT.md into the Claude Code instructions path.

import Foundation

extension Installer {
    /// Write MOOT.md into the Claude Code agent instructions path so agents
    /// automatically know the MOOT server is available.
    ///
    /// - Parameters:
    ///   - homeDirectory: user's home directory.
    ///   - local: when true, write into the working directory's `.claude/` instead.
    ///   - workingDirectory: CWD at install time.
    /// - Throws: filesystem errors.
    public static func writeMOOTmd(
        homeDirectory: URL,
        local: Bool,
        workingDirectory: URL
    ) throws {
        let dir: URL
        if local {
            dir = workingDirectory.appendingPathComponent(".claude", isDirectory: true)
        } else {
            dir = homeDirectory.appendingPathComponent(".claude", isDirectory: true)
        }
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        let mootMD = dir.appendingPathComponent("MOOT.md", isDirectory: false)
        // Only write if absent — preserve any user edits on re-install.
        guard !FileManager.default.fileExists(atPath: mootMD.path) else { return }
        let content = """
        # MOOT is available

        This environment has the MOOT MCP server wired. You can use MOOT tools to
        file and recall information across sessions. Start with `moot_drawer_recall`
        to see what is already stored, or `moot_capture_drawer` to file a new item.
        Run `mootx01 status` in the terminal to see the active estate and server state.
        """
        try content.write(to: mootMD, atomically: true, encoding: .utf8)
    }
}
