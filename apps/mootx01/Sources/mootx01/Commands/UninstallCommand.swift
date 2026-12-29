// UninstallCommand.swift
//
// Reverse of InstallCommand: removes mootx01 config entries, permission
// grants, and optionally estate databases from all configured clients.
//
// A FULL uninstall (no --target) then offers to remove the user's data —
// the estate databases (default + named) and the moot-mgr history store —
// behind an explicit typed-'yes' confirmation, and moves it to the Trash
// rather than hard-deleting, so the user has a recovery window. `--purge`
// pre-selects removal for automation; `--purge --yes` skips the prompt
// entirely. A targeted uninstall never touches data.

import ArgumentParser
import Foundation
import GeniusLocusKit
import MootInstallerCore

struct UninstallCommand: AsyncParsableCommand {
    static let configuration = CommandConfiguration(
        commandName: "uninstall",
        abstract: "Remove mootx01 from MCP clients."
    )

    @Option(name: .long, help: "Comma-separated client ids to uninstall. Default: all wired.")
    var target: String?

    @Flag(name: .shortAndLong, help: "Skip prompts; uninstall from all wired clients.")
    var yes: Bool = false

    @Flag(name: .long, help: "Also remove all estate databases and the moot-mgr history (moved to the Trash after a typed confirmation; --yes skips the prompt).")
    var purge: Bool = false
}
