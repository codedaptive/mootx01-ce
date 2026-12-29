// Installer+PathWrapper.swift
//
// Writes and resolves the PATH `exec` wrapper script.

import Foundation

extension Installer {
    /// Marker comment embedded in every PATH wrapper this installer writes.
    /// `resolvePathWrapper` keys on it to distinguish our wrapper from an
    /// arbitrary user script that happens to sit at the PATH entry.
    static let pathWrapperMarker = "mootx01 PATH wrapper"

    /// Write the PATH entry as a tiny `exec` wrapper script rather than a
    /// symlink.
    ///
    /// A symlink here is broken by construction: `Bundle.main` derives the
    /// executable's directory from the path it was INVOKED as, without
    /// resolving a symlink at that path — so a
    /// `~/.local/bin/mootx01 → ~/.mootx01/bin/mootx01` symlink makes every
    /// `Bundle.module` target (LatticeLib, EideticLib, swift-crypto) look for
    /// its `<Target>_<Target>.bundle` in `~/.local/bin`, where nothing is
    /// installed, and fatalError on the first resource touch.
    /// `exec "<real>" "$@"` re-launches with argv[0] = the install dir, so
    /// the bundles co-located by `copyResourceBundles` resolve correctly.
    ///
    /// Replaces whatever sits at `path` (prior wrapper, legacy symlink —
    /// including a dangling one — or stray file).
    static func writePathWrapper(at path: URL, execTarget: URL) throws {
        let fm = FileManager.default
        // lstat semantics: a dangling legacy symlink reports false from
        // fileExists but still blocks the write.
        if (try? fm.destinationOfSymbolicLink(atPath: path.path)) != nil
            || fm.fileExists(atPath: path.path) {
            try fm.removeItem(at: path)
        }
        // Shell-escape the target path: replace single quotes with
        // the shell idiom '\'' (end quote, literal quote, reopen quote) and
        // wrap in single quotes. This is safe for any path including those
        // with double quotes, backticks, dollar signs, or spaces.
        let escapedPath = "'" + execTarget.path.replacingOccurrences(of: "'", with: "'\\''") + "'"
        let script = """
        #!/bin/sh
        # \(pathWrapperMarker) — exec the real binary from its install dir so
        # SPM resource bundles (<Target>_<Target>.bundle) resolve beside the
        # executable. A symlink here breaks that lookup. Written by
        # Installer.writePathWrapper.
        exec \(escapedPath) "$@"
        """
        try script.write(to: path, atomically: true, encoding: .utf8)
        try fm.setAttributes([.posixPermissions: 0o755], ofItemAtPath: path.path)
    }

    /// If `url` is a PATH wrapper written by `writePathWrapper`, return the
    /// exec target it points at;
    /// otherwise return `url` unchanged. Symlink resolution handles the
    /// legacy layout; this handles the wrapper layout — without it, an
    /// install run with `sourcePath` = the PATH entry would copy the shell
    /// script over the real binary.
    static func resolvePathWrapper(_ url: URL) -> URL {
        guard let handle = try? FileHandle(forReadingFrom: url),
              let head = try? handle.read(upToCount: 512),
              let text = String(data: head, encoding: .utf8),
              text.hasPrefix("#!"),
              text.contains(pathWrapperMarker),
              let execLine = text.split(separator: "\n").last(where: { $0.hasPrefix("exec ") }),
              let target = Self.extractExecTarget(String(execLine))
        else { return url }
        return URL(fileURLWithPath: target)
    }

    /// Extract the binary path from an `exec` line that may use single-quote
    /// or double-quote escaping. Handles both the new `exec '/path'` format
    /// and the legacy `exec "/path"` format.
    private static func extractExecTarget(_ line: String) -> String? {
        let trimmed = line.trimmingCharacters(in: .whitespaces)
        // New format: exec '/path/with '\''quotes'\'''
        if let sqRange = trimmed.range(of: "exec '") {
            let afterExec = trimmed[sqRange.upperBound...]
            // Unescape '\'' back to ' and strip trailing ' before " $@"
            let pathPart = String(afterExec).components(separatedBy: "' \"$@\"").first
                ?? String(afterExec).components(separatedBy: "'").first
                ?? String(afterExec)
            return pathPart.replacingOccurrences(of: "'\\''", with: "'")
        }
        // Legacy format: exec "/path"
        if let dqRange = trimmed.range(of: "exec \"") {
            let afterExec = trimmed[dqRange.upperBound...]
            return afterExec.split(separator: "\"").first.map(String.init)
        }
        return nil
    }
}
