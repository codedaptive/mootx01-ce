// MootEntry.swift
//
// MootEntry: the `@main` entry point for the `mootx01` unified CLI binary.
//
// Default subcommand: when stdin is a pipe (non-interactive) and no
// explicit subcommand is given, `mootx01` behaves as `mootx01 serve`.
// This preserves compatibility with existing MCP client configs that
// specify `"command": "mootx01"` without a subcommand. In a terminal
// (stdin is a TTY), no subcommand is injected, so `mootx01 --help` and a
// bare `mootx01` print standard CLI usage instead of starting the server.
//
// argv0 dispatch: invoked as `mootx01-proxy` (argv[0]'s
// last path component — typically via a symlink to the same binary) with
// no explicit subcommand, `mootx01` behaves as `mootx01 proxy`. This lets
// an MCP client whose config schema can only express a bare `command`
// string (no `args` array) reach ProxyCommand without an args array —
// see ArgvDispatch.swift (MootInstallerCore) for the full rationale.
// The `mootx01-botLink` argv0 route PREPENDS `botlink`, so
// `mootx01-botLink ping` reaches `botlink ping`: the cloud agent's
// one-shot data path (see BotLinkCommand.swift).
// Symlink placement: `Installer.placeBinary()` writes
// relative symlinks `mootx01-proxy → mootx01` and `mootx01-botLink →
// mootx01` in the same directory as the installed binary. MCP client
// configs that specify `"command": "mootx01-proxy"` invoke the proxy
// subcommand via argv0 dispatch above; cloud agents exec `mootx01-botLink`.
// Uninstall removes both when it removes the install root. No separate
// PATH entry is needed — same-dir placement means all names are equally
// reachable via the single PATH-visible directory.

import ArgumentParser
import AriaMCP
import Foundation
import GeniusLocusKit
import MootInstallerCore
import MootProductIdentity
import NeuronKit

@main
enum MootEntry {
    static func main() async {
        // NeuronKit logs under whatever subsystem its host names, and this is
        // the host: one subsystem for the whole product, so one Console
        // filter still shows everything. Set before any NeuronKit work, since
        // its loggers bind on first use.
        NeuronKitLogging.subsystem = MootProductIdentity.Logging.subsystem
        let rawArgs = Array(CommandLine.arguments.dropFirst())
        var args = rawArgs
        #if os(macOS)
        // Both defaults (argv0 → proxy, bare-pipe → serve) are resolved by
        // one tested decision point — see ArgvDispatch.resolvedArguments's
        // doc comment for the exact precedence. Neither fires when an
        // explicit subcommand (or --help/--version) was already given.
        args = ArgvDispatch.resolvedArguments(
            argv0: CommandLine.arguments.first ?? "mootx01",
            rawArgs: rawArgs,
            stdinIsPipe: isatty(FileHandle.standardInput.fileDescriptor) == 0
        )
        #endif
        await Mootx01.main(args)
    }
}
