// MootMain.swift
//
// The `mootx01` root command: the subcommand registry and the version literals.
// The `@main` entry point and its argv dispatch are in MootEntry.swift.
// This file keeps its name: the version procedure and the docs name it as the home of `Mootx01`.
//
// On macOS: full subcommand surface including `serve`/`proxy`.
// On Linux: the same surface without serve, proxy, drain, reindex, dream, upgrade, unlock and lock (not registered off macOS).

import ArgumentParser
import AriaMCP
import Foundation
import GeniusLocusKit
import MootInstallerCore
import MootProductIdentity
import NeuronKit

struct Mootx01: AsyncParsableCommand {

    /// SemVer for the installed binary. Development builds carry the beta
    /// pre-release component; stable builds use a bare numeric version.
    /// The human-facing --version string adds the date via `versionDisplay`.
    static let currentVersion = "1.2.0-rc3"

    /// Release date stamp shown alongside the version by --version.
    static let releaseDate = "2026-12-30"

    /// The first line printed by --version. Its text is a shared output
    /// contract; do not alter it.
    static let versionDisplay = "\(currentVersion) (\(releaseDate))"

    /// The complete --version text. Converter identities come from the product
    /// paths that use them, rather than duplicating ContextDistillLib literals.
    static var versionOutput: String {
        let hydration = GeniusLocusKit.distillationConverter
        let recall = RecallDistillation.converter
        return """
        \(versionDisplay)
        converter hydration \(hydration.id) \(hydration.converterVersion)
        converter recall \(recall.id) \(recall.converterVersion)
        """
    }

    static var configuration: CommandConfiguration {
        #if os(macOS)
        return CommandConfiguration(
            commandName: "mootx01",
            abstract: "ARIA MCP server and estate management tool.",
            discussion: """
            Run `mootx01 serve` (or just `mootx01` when stdin is a pipe) to start
            the ARIA MCP server. Use `mootx01 install` to wire it into your MCP clients.
            Use `mootx01 upgrade` to replace the binary from a local build and
            restart background services.
            """,
            version: versionOutput,
            subcommands: [
                ServeCommand.self,
                ProxyCommand.self,
                DrainCommand.self,
                ReindexCommand.self,
                DreamCommand.self,
                InstallCommand.self,
                UpgradeCommand.self,
                UninstallCommand.self,
                DbCommand.self,
                PreferenceCommand.self,
                FactsCommand.self,
                RecallEffortCommand.self,
                CandidatePickCommand.self,
                JevJudgeCommand.self,
                ModelsCommand.self,
                StatusCommand.self,
                QueryCommand.self,
                // One-shot MCP transport for cloud agents (also the
                // mootx01-botLink argv0 symlink target).
                BotLinkCommand.self,
                // Out-of-band sensitivity unlock / lock.
                UnlockCommand.self,
                LockCommand.self,
                // Feature toggles.
                EnableCommand.self,
                DisableCommand.self,
                CodexMemoryCommand.self,
                CodexHookCommand.self,
                // Harness Memory Mode hook handler. Not shown in --help;
                // invoked by ~/.mootx01/hooks/capture-harness-memory.sh.
                HookCaptureCommand.self,
            ]
        )
        #else
        return CommandConfiguration(
            commandName: "mootx01",
            abstract: "ARIA MCP estate management tool (Linux: serve requires macOS).",
            version: versionOutput,
            subcommands: [
                InstallCommand.self,
                UninstallCommand.self,
                DbCommand.self,
                PreferenceCommand.self,
                FactsCommand.self,
                RecallEffortCommand.self,
                CandidatePickCommand.self,
                JevJudgeCommand.self,
                ModelsCommand.self,
                StatusCommand.self,
                QueryCommand.self,
                // One-shot MCP transport for cloud agents. Registered
                // like QueryCommand on both platforms — the HTTP path is
                // Foundation-only, and the subprocess path shares query's
                // serve-availability caveat on Linux.
                BotLinkCommand.self,
                EnableCommand.self,
                DisableCommand.self,
                CodexMemoryCommand.self,
                CodexHookCommand.self,
                // Harness Memory Mode hook handler. Not shown in --help;
                // invoked by ~/.mootx01/hooks/capture-harness-memory.sh.
                HookCaptureCommand.self,
            ]
        )
        #endif
    }
}
