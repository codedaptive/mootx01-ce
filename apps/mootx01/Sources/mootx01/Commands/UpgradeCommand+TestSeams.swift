// UpgradeCommand+TestSeams.swift
//
// MARK: - test seams
//
// The task-local test seams, in one extension, the only code in this file.

import Foundation
import MootInstallerCore

extension UpgradeCommand {
    /// The home directory `run` resolves everything against (binary, plugins, launchd).
    /// Exists for tests, which bind a scratch directory so a real `run()` places files and
    /// reads state nowhere near the machine's own install; replaces
    /// `FileManager.default.homeDirectoryForCurrentUser`. Production leaves it nil.
    @TaskLocal static var homeDirectoryOverride: URL?

    /// The release client `run` queries for the newest tag. Exists for tests, which bind a
    /// downloader whose fetch function is a stub so no request leaves the process; replaces
    /// the `URLSession`-backed `ReleaseDownloader(repo:currentVersion:)`. Production leaves
    /// it nil.
    @TaskLocal static var releaseDownloaderOverride: ReleaseDownloader?

    /// Builds the install routine's steps from the home, the installed binary and the payload
    /// model directories. Exists for tests, which bind a recorder so a real `run()` seeds no
    /// settings, fetches no model, converges no plugin, edits no permission and restarts no
    /// agent; replaces `InstallConvergence.Steps.production(home:binaryURL:payloadDirectories:)`.
    /// Production leaves it nil. `@Sendable` is what makes the optional closure a legal
    /// task-local value; the factory is called synchronously on the task that reads it.
    @TaskLocal static var installStepsFactory: (@Sendable (_ home: URL, _ binaryURL: URL, _ payloadDirectories: [URL]) -> InstallConvergence.Steps)?

    /// The install routine's steps: the bound factory's when a test supplied one, the
    /// production steps otherwise.
    static func installSteps(home: URL, binaryURL: URL, payloadDirectories: [URL]) -> InstallConvergence.Steps {
        guard let factory = installStepsFactory else {
            return .production(home: home, binaryURL: binaryURL, payloadDirectories: payloadDirectories)
        }
        return factory(home, binaryURL, payloadDirectories)
    }

    /// The Codex CLI runner for every call the plugin-manifest refresh makes: the listing
    /// (`codex plugin list --json`) and, once it reports mootx01@mootx01 installed and enabled,
    /// the marketplace add, plugin add and verifying listing. Tests bind a recording stub, so
    /// no `codex` process starts. Production leaves it nil, so each call runs the real `codex`.
    @TaskLocal static var codexPluginRunnerOverride: (any CodexPluginCLIRunning)?

    /// The runner the plugin-manifest refresh is given: the bound override when a test supplied one,
    /// otherwise `ProcessCodexPluginCLIRunner()`, where each `codex` run waits up to 60 s plus a 7 s grace.
    static func codexPluginRunner() -> any CodexPluginCLIRunning {
        codexPluginRunnerOverride ?? ProcessCodexPluginCLIRunner()
    }
}
