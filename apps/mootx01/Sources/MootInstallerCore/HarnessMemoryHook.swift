// HarnessMemoryHook.swift
//
// Harness Memory Mode: the capture hook script. Overview: HarnessMemoryPaths.swift.

import Foundation

/// Hook script installation. The script is a thin shim that delegates all
/// logic to `mootx01 hook-capture` — no interpreter assumption (python3,
/// jq, etc.) because the mootx01 binary is the only guaranteed runtime
/// in the hook environment.
public enum HarnessMemoryHook {

    /// Shell script content for the capture hook.
    /// - Parameter binaryPath: absolute path to the installed `mootx01` binary.
    public static func scriptContent(binaryPath: String) -> String {
        // Quotes around binaryPath handle spaces in the home directory path.
        """
        #!/bin/sh
        # capture-harness-memory.sh
        # Installed by: mootx01 enable harness-memory
        # Re-generated on each enable — do not edit manually.
        #
        # Reads Claude Code PreToolUse JSON from stdin. If the target path is
        # inside ~/.claude/projects/*/memory/*, captures the write body into the
        # MOOTx01 estate and denies the disk write with a teaching message.
        # If the estate daemon is unreachable, allows the write so the session
        # is not blocked; mootx01 enable harness-memory re-runs the ingest
        # sweep to move any stragglers into the estate later.
        exec "\(binaryPath)" hook-capture
        """
    }

    /// Write the hook script to `url`, creating parent directories and
    /// marking the file executable (mode 0755).
    public static func install(at url: URL, binaryPath: String) throws {
        try FileManager.default.createDirectory(
            at: url.deletingLastPathComponent(),
            withIntermediateDirectories: true
        )
        let content = scriptContent(binaryPath: binaryPath)
        try content.write(to: url, atomically: true, encoding: .utf8)
        // chmod +x: posixPermissions 0o755 = rwxr-xr-x
        try FileManager.default.setAttributes(
            [.posixPermissions: 0o755 as NSNumber],
            ofItemAtPath: url.path
        )
    }

    @discardableResult
    public static func remove(at url: URL) throws -> Bool {
        var isDirectory: ObjCBool = false
        guard FileManager.default.fileExists(atPath: url.path, isDirectory: &isDirectory) else { return false }
        guard !isDirectory.boolValue else { throw HarnessMemoryHookDirectoryError(path: url.path) }
        try FileManager.default.removeItem(at: url)
        return true
    }
}
