// CodexPluginCLIRunning.swift
//
// The Codex CLI seam for plugin registration. Installer: CodexPluginInstaller.swift.

import Foundation

/// A bounded, noninteractive Codex invocation. Nil means unavailable or failed.
public protocol CodexPluginCLIRunning: Sendable {
    func run(arguments: [String], homeDirectory: URL) -> String?
}
