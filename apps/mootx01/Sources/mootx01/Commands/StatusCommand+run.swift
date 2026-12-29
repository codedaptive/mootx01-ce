// StatusCommand+run.swift
//
// StatusCommand.run, the status report, with its byte formatter.

import ArgumentParser
import FactExtractionKit
import Foundation
import GeniusLocusKit
import MootFactExtractorActivation
import MootInstallerCore

extension StatusCommand {
    func run() async throws {
        let home = FileManager.default.homeDirectoryForCurrentUser
        let env = ProcessInfo.processInfo.environment

        // Catalog load to resolve the active record's PID file path.
        // `EstateCatalog.load()` is read-only and fast; a catalog that does
        // not exist yet (first install) returns `.failure`, and `pidURL`
        // remains nil — the PID observation is skipped, which is correct
        // (no serve has ever run on this machine).
        let activeRecord = try? EstateCatalog.load().active
        // The PID file is `estate.pid` inside the estate's own directory,
        // not `mootx01.pid` at the catalog root. The path is owned by the
        // estate record to stay in sync with serve and upgrade.
        let pidURL: URL? = activeRecord?.pidURL

        print("mootx01 status")
        print("─────────────────────────────────")

        // Server state — OBSERVED vocabulary: a PID file, a
        // launchd registration, or an answering TCP port is NEVER equated
        // with a running/ready server. Readiness belongs exclusively to the
        // signed provider's OWN authenticated report; port liveness never
        // elects. This command reports OBSERVATIONS, classified:
        //   - registration: does a daemon LaunchAgent plist exist (legacy
        //     raw-serve label or the bundle label)?
        //   - port: does something accept a TCP connection (identity
        //     unverified — could be any process)?
        //   - provider report: the descriptor/authenticated readiness surface
        //     remains authoritative; a registration or open port alone is not.
        let residentPort = residentProbePort(environment: env)
        #if os(macOS)
        // Run the authenticated ownership probe so the provider's
        // verbatim state flows into `observedServerStatus`. This surface owns no
        // second copy of the arbiter vocabulary; the format rule lives in
        // `LaunchAgent.authenticatedBundledOwner`.
        // The probe is fail-closed: subprocess failure, JSON parse error, and
        // any unrecognised outcome map to `.absent` or `.unauthenticated`, never
        // to a false `.healthy`.
        let ownerOutcome = ProviderOwnershipProbe().detect(homeDirectory: home)
        let providerReportedState = LaunchAgent.authenticatedBundledOwner(outcome: ownerOutcome)
        let legacyRegistered = FileManager.default.fileExists(
            atPath: MootPaths.daemonPlistURL(homeDirectory: home).path
        )
        let bundleRegistered = FileManager.default.fileExists(
            atPath: DaemonBundle.launchAgentPlistURL(homeDirectory: home).path
        )
        let registration: LaunchAgent.DaemonRegistrationObservation =
            (legacyRegistered || bundleRegistered) ? .registered : .none
        let port: LaunchAgent.DaemonPortObservation =
            ResidentPortProbe.isListening(port: residentPort) ? .answering : .unbound
        print("Server: \(LaunchAgent.observedServerStatus(registration: registration, port: port, providerReportedState: providerReportedState))")
        if bundleRegistered {
            print("Daemon provider bundle: enabled registration present (launchd: \(DaemonBundle.launchAgentLabel))")
        }
        // "registered (not started)" on its own sends the user to the logs.
        // The provider wrote why it declined to host as its exit report;
        // quote it here so the next step (usually `mootx01 upgrade`) is on
        // the status screen rather than in a file.
        if providerReportedState == nil, bundleRegistered, port == .unbound {
            for line in ProviderLastExit.explanationLines(homeDirectory: home) {
                print(line)
            }
        }
        #else
        print("Server: \(ResidentPortProbe.isListening(port: residentPort) ? "port answering (unverified — not proof of readiness)" : "not running")")
        #endif
        // A PID file whose process is verifiably a live mootx01 binary is an
        // OBSERVATION worth surfacing (identity-verified, still not
        // readiness); a stale one is removed.
        if let pidURL, let marker = ResidentMarker.read(at: pidURL) {
            if marker.namesLiveResident {
                print("Foreground serve process: PID \(marker.pid) (identity-verified mootx01; not proof of resident readiness)")
            } else if FileManager.default.fileExists(atPath: pidURL.path) {
                try? FileManager.default.removeItem(at: pidURL)
            }
        }

        // Active estate, from the catalog. Status reports; it does not create
        // the catalog, so a machine that has never run install or serve says so.
        switch Result(catching: { try EstateCatalog.load().active }) {
        case .success(let active):
            print("Active estate: \(active.name)")
            // The fact chain's stage rows come from the same estate open as the
            // floor; an estate not yet created holds none, so every switch is
            // at its default.
            var chainPreferences: Result<FactChainPreferences, any Error> = .success(.unset)
            let estateURL = active.databaseURL
            if FileManager.default.fileExists(atPath: estateURL.path) {
                let attrs = try? FileManager.default.attributesOfItem(atPath: estateURL.path)
                let size = attrs?[.size] as? Int ?? 0
                print("Estate file: \(estateURL.path) (\(formatBytes(size)))")
                do {
                    let (floor, preferences) = try await withOpenEstate(db: nil, command: "status") { kit, handle in
                        (try await kit.storedFactConfidenceFloor(for: handle),
                         try await FactChainPreferences.read(from: try await kit.preferenceTable(for: handle)))
                    }
                    chainPreferences = .success(preferences)
                    print("Fact confidence floor: \(GeniusLocusKit.factConfidenceFloorText(floor ?? FactConfidenceFloor.defaultValue))"
                          + (floor == nil ? " (unset)" : ""))
                } catch let exit as ExitCode {
                    throw exit
                } catch {
                    print("Fact confidence floor: unavailable (\(error))")
                    chainPreferences = .failure(error)
                }
            } else {
                print("Estate file: not yet created (run `mootx01 serve` to initialise)")
            }
            // The model packages `mootx01 models install` placed for this
            // estate's settings, each with its weights ID.
            let settingsDirectory = active.kind == .registered ? EstateCatalog.configurationDirectory : active.directory
            let models = ModelPackageInstaller.statusLines(settingsDirectory: settingsDirectory)
            print(models.isEmpty ? "Installed models: none" : "Installed models:")
            for line in models { print(line) }
            // The fact chain's stage switches (package paths from the settings, stage rows from
            // the estate's preferences), each with its effective value and where it came from
            // (setting, package or default).
            switch chainPreferences {
            case .success(let preferences):
                for line in FactChainSwitches.statusLines(settingsDirectory: settingsDirectory, preferences: preferences) { print(line) }
            case .failure(let error):
                print("Fact threshold mode: unavailable (\(error))")
                print("Fact judge: unavailable (\(error))")
            }
        case .failure(let error):
            print("Active estate: none (\(error))")
        }

        // Recorded mounts: the catalog's mounted list, active estate first. Read from
        // the catalog file only; a machine with no catalog omits the section.
        if let catalog = try? EstateCatalog.load() {
            print("")
            print("Recorded mounts:")
            for (index, name) in catalog.mounted.enumerated() {
                print(index == 0 ? "  \(name) (active)" : "  \(name)")
            }
        }

        // Wired clients.
        print("")
        print("Wired clients:")
        var found = false
        for client in MCPClients.supported {
            // Format-aware wired detection (JSON per-client key, TOML table,
            // YAML entry line).
            if client.wired(homeDirectory: home) {
                print("  ✓ \(client.displayName)")
                found = true
            }
        }
        if !found {
            print("  (none — run `mootx01 install` to wire clients)")
        }

        print("")
    }

    // MARK: - Helpers

    private func formatBytes(_ bytes: Int) -> String {
        if bytes < 1024 { return "\(bytes) B" }
        if bytes < 1024 * 1024 { return "\(bytes / 1024) KB" }
        return "\(bytes / (1024 * 1024)) MB"
    }
}
