// SetupViewModel.swift
//
// Drives the setup assistant: detects installed MCP clients, tracks
// user selection, runs wiring, and reports results. Wiring runs the CLI
// `mootx01 install` as a subprocess (runInstall). MootInstallerCore
// supplies client detection, the client registry (MCPClients),
// InstallDepth and MootPaths (placed binary path, resident port). The
// app-support directory comes from MootProductIdentity.
// The convergence value types and the pure convergence helpers are in
// their own files (ConvergenceGroup.swift and its siblings, SetupViewModel+*.swift).
//
// Over 150 lines: the class's private state (home, binaryPath, daemonURL, logger,
// convergenceOutcome's setter), the private members that use it and the private helpers
// they call cannot leave this file without widening access.

import Foundation
import MootInstallerCore
import MootProductIdentity
import OSLog

/// Detects clients and coordinates interactive installs and background convergence.
@MainActor
@Observable
final class SetupViewModel {

    // MARK: - Published state

    var phase: SetupPhase = .detecting
    var clients: [ClientItem] = []
    var results: [String] = []
    var skipped: [String] = []

    /// Integration depth the user picks (Server only / Skills / Full plugin).
    /// Passed to `mootx01 install --mode`. The picker preselects the fullest
    /// integration (`InstallDepth.default`) and the user confirms or changes it
    /// before Connect installs anything.
    var depth: InstallDepth = .default

    /// Set when background convergence finishes and shown on the selecting and
    /// complete screens. Kept separate from `results`/`skipped`, which hold the
    /// interactive Connect outcome, so the two never conflate.
    private(set) var convergenceOutcome: ConvergenceOutcome?

    // MARK: - Derived

    /// At least one client is selected.
    var canInstall: Bool {
        clients.contains { $0.isSelected }
    }

    var detectedCount: Int {
        clients.filter(\.isDetected).count
    }

    /// Localized convergence lines for the view; reading them never changes phase.
    var convergenceMessage: [String] {
        convergenceOutcome.map {
            Self.convergenceMessageLines(for: $0, bundle: SetupStrings.bundle, locale: .current)
        } ?? []
    }

    // MARK: - Private

    private let home: URL
    private let binaryPath: String
    private let daemonURL: String
    private static let logger = Logger(subsystem: "com.mootx01.kit", category: "Mootx01Setup")

    // MARK: - Init

    /// Resolves the user's home, placed CLI binary, and resident daemon URL.
    init() {
        self.home = FileManager.default.homeDirectoryForCurrentUser

        // Resolve the placed binary path. The .pkg postinstall can skip or
        // fail to place bin/ (staged bin/ a symlink or absent, unsafe install
        // directory); with no binary there, the fallback below applies.
        let placed = MootPaths.installedBinaryURL(homeDirectory: home)
        if FileManager.default.fileExists(atPath: placed.path) {
            self.binaryPath = placed.path
        } else {
            // Fallback: this app's own executable, not the CLI. runInstall
            // would launch a second copy of this app with `install`
            // arguments (SPEC BUG-5); whether to fail here instead is R-4.
            self.binaryPath = Bundle.main.executablePath ?? placed.path
        }

        // daemonURL is stored and never read (SPEC BUG-4). Its port comes from
        // the Application Support directory's port file if valid, else the default.
        let port = MootPaths.resolvedResidentPort(
            dataDir: MootProductIdentity.Storage.applicationSupportDirectory(homeDirectory: home))
        self.daemonURL = "http://127.0.0.1:\(port)"
    }

    // MARK: - Actions

    /// Scan for installed MCP clients. Called on appear.
    func detect() {
        phase = .detecting
        clients = Self.clientItems(for: MCPClients.supported, homeDirectory: home)
        phase = .selecting

        // Refresh direct-entry and plugin-owned connections without prompting:
        // plugin depth where a plugin owns the connection, server otherwise.
        // Both kinds start deselected, so Connect alone would skip them.
        // This is independent of the interactive depth picker and reports its
        // outcome in the window without changing phase. Each group runs
        // `mootx01 install --target <wired-ids> --mode <group-depth> --yes`
        // (plus `--vault-off` when the daemon plist records vault-off).
        // The .pkg postinstall attempts to open this app as $HOME's owner (the
        // /dev/console owner only when $HOME's owner cannot be determined)
        // and never as root; each install runs as the user running this app.
        // No-op when neither kind of connection exists.
        convergeAlreadyWired()
    }

    /// Reinstalls direct-entry and plugin-owned connections at their detected
    /// depth without changing phase, and logs failed groups even when others succeed.
    private func convergeAlreadyWired() {
        let groups = Self.convergenceGroups(for: clients, homeDirectory: home)
        guard !groups.isEmpty else { return }
        let launchPath = binaryPath
        // Preserve the vault posture: if the daemon plist has MOOTX01_VAULT=0
        // (the user chose --vault-off), pass --vault-off so convergence does
        // not silently re-enable vault tools.
        let vaultOff = Self.readDaemonVaultPosture(home: home)
        Task {
            let outcome = await Self.runConvergence(
                groups: groups, launchPath: launchPath, vaultOff: vaultOff,
                install: Self.runInstall)
            self.convergenceOutcome = outcome
            switch outcome {
            case .reinstalled:
                break
            case .issue(let lines), .partial(_, let lines):
                Self.logger.error("Background convergence reported: \(lines.joined(separator: "; "))")
            }
        }
    }

    /// Toggle selection for a client.
    func toggle(_ id: String) {
        guard let idx = clients.firstIndex(where: { $0.id == id }) else { return }
        clients[idx].isSelected.toggle()
    }

    /// Select all detected clients.
    func selectAll() {
        for i in clients.indices where clients[i].isDetected {
            clients[i].isSelected = true
        }
    }

    /// Wire the selected clients.
    func install() {
        phase = .installing
        results = []
        skipped = []

        let selected = clients.filter(\.isSelected)
        guard !selected.isEmpty else { phase = .complete; return }

        // Run `mootx01 install` for the selected clients. The CLI is the single
        // source of truth for a complete install (client wiring, plugin/skill
        // depth, resident daemon, management console). Do not reimplement those
        // steps here: a copy drifts from the CLI, e.g. by omitting the daemon.
        //
        // The subprocess runs off the main actor: waitUntilExit there would
        // freeze the UI while the .installing progress view is shown.
        let ids = selected.map(\.client.id).joined(separator: ",")
        let names = selected.map(\.client.displayName)
        let launchPath = binaryPath
        let mode = depth.rawValue

        Task {
            let (results, skipped) = await Self.runInstall(
                launchPath: launchPath, ids: ids, mode: mode, names: names)
            self.results = results
            self.skipped = skipped
            self.phase = .complete
        }
    }

    /// Reads the daemon LaunchAgent plist's MOOTX01_VAULT value. Returns true
    /// when the prior posture was vault-off (MOOTX01_VAULT=0).
    private static func readDaemonVaultPosture(home: URL) -> Bool {
        let plistURL = home
            .appendingPathComponent("Library/LaunchAgents/com.mootx01.daemon.plist")
        guard let data = try? Data(contentsOf: plistURL),
              let plist = try? PropertyListSerialization.propertyList(
                from: data, format: nil) as? [String: Any],
              let envVars = plist["EnvironmentVariables"] as? [String: String]
        else { return false }
        return envVars["MOOTX01_VAULT"] == "0"
    }

    /// Run the CLI install off the main actor and return (results, skipped).
    private nonisolated static func runInstall(
        launchPath: String, ids: String, mode: String, names: [String], vaultOff: Bool = false
    ) async -> ([String], [String]) {
        let proc = Process()
        proc.executableURL = URL(fileURLWithPath: launchPath)
        var args = ["install", "--target", ids, "--mode", mode, "--yes"]
        if vaultOff { args.append("--vault-off") }
        proc.arguments = args
        let pipe = Pipe()
        proc.standardOutput = pipe
        proc.standardError = pipe

        do {
            try proc.run()
            // Drain the pipe BEFORE waitUntilExit — a full pipe buffer would
            // deadlock the child.
            let data = pipe.fileHandleForReading.readDataToEndOfFile()
            proc.waitUntilExit()
            let output = String(data: data, encoding: .utf8) ?? ""
            if proc.terminationStatus == 0 {
                return (names, [])
            }
            let tail = output.split(separator: "\n").suffix(6).map(String.init)
            let format = String(
                localized: "setup.install.exited", defaultValue: "mootx01 install exited %@",
                bundle: SetupStrings.bundle, locale: .current)
            let message = String(format: format, locale: Locale.current, String(proc.terminationStatus))
            return ([], [message] + tail)
        } catch {
            let format = String(
                localized: "setup.install.couldNotRun", defaultValue: "Could not run mootx01 install: %@",
                bundle: SetupStrings.bundle, locale: .current)
            let message = String(format: format, locale: Locale.current, error.localizedDescription)
            return ([], [message])
        }
    }
}
