// DepthInstaller+WriteSkill.swift
//
// Mode 2: writes the canonical SKILL.md.

import Foundation

extension DepthInstaller {
    /// Mode 2: write the embedded canonical SKILL.md to the host's skillUserPath.
    static func writeSkill(
        host: InstallMapHost,
        bundle: InstallBundle = .embedded,
        homeDirectory: URL
    ) throws -> DepthOutcome {
        let dest = expandTilde(host.skillUserPath, homeDirectory: homeDirectory)
        let dir = dest.deletingLastPathComponent()
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        // §4.2: back up any existing skill file before overwriting.
        try Installer.backupExisting(at: dest)
        try bundle.skillMarkdown(forHostID: host.id)
            .write(to: dest, atomically: true, encoding: .utf8)
        return .skills(path: dest.path)
    }
}
