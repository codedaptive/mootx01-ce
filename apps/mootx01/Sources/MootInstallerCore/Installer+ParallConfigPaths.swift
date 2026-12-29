// Installer+ParallConfigPaths.swift
//
// Finds a client's config files inside Parall app instances.

import Foundation

extension Installer {
    /// Scan ~/Library/Application Support/Parall/ for sandboxed app instances
    /// that contain a config file matching this client's config filename.
    ///
    /// Parall creates per-instance directories under that path; each instance
    /// that has the client installed has the client's config file at the root
    /// of its instance directory (e.g. Parall/claude-a/claude_desktop_config.json).
    ///
    /// The match is by filename only (last path component of `client.configPath`),
    /// so any client whose config filename is unique to that client is auto-discovered
    /// without knowing the Parall instance name in advance.
    ///
    /// Returns absolute URLs of every matching config file found. Returns [] when
    /// the Parall directory does not exist or contains no matching instances.
    ///
    /// - Parameters:
    ///   - client: The MCPClient whose config filename to search for.
    ///   - homeDirectory: The user's home directory.
    public static func parallConfigPaths(
        client: MCPClient,
        homeDirectory: URL
    ) -> [URL] {
        let parallRoot = homeDirectory
            .appendingPathComponent("Library/Application Support/Parall")
        let targetFilename = URL(fileURLWithPath: client.configPath).lastPathComponent
        // e.g. "claude_desktop_config.json" from
        // "Library/Application Support/Claude/claude_desktop_config.json"

        let fm = FileManager.default
        guard let instances = try? fm.contentsOfDirectory(
            at: parallRoot,
            includingPropertiesForKeys: [.isDirectoryKey],
            options: .skipsHiddenFiles
        ) else { return [] }

        return instances.compactMap { instanceDir -> URL? in
            guard (try? instanceDir.resourceValues(forKeys: [.isDirectoryKey]).isDirectory) == true
            else { return nil }
            let candidate = instanceDir.appendingPathComponent(targetFilename)
            return fm.fileExists(atPath: candidate.path) ? candidate : nil
        }.sorted { $0.path < $1.path }  // stable order for install output
    }
}
