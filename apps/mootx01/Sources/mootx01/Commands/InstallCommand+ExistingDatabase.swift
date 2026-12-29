// InstallCommand+ExistingDatabase.swift
//
// The reinstall contract: reuse or replace an existing default estate, and stop the resident services first.

import ArgumentParser
import AriaMCP
import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import MootInstallerCore
import MootProductIdentity

extension InstallCommand {
    // MARK: - Existing-database disposition (reinstall contract)

    /// Reuse-or-replace flow for a pre-existing default estate. The
    /// decision matrix lives in `DataRetention.decideExistingDb`
    /// (unit-tested); this wrapper owns the prompts, the service stop, and
    /// the exit codes. The launchd services are booted out before the stores
    /// move, and the normal install flow re-registers them.
    ///
    /// The existing estate is the catalog's default record. The catalog opens
    /// after upgrade's pre-catalog estate steps, which run at `now`; opening it
    /// creates it on a first install.
    func handleExistingDatabase(homeDirectory home: URL, now: Date) async throws {
        let configuration = EstateCatalog.configurationDirectory
        var catalog: EstateCatalog
        do {
            catalog = try await Self.catalogAfterUpgradeEstateSteps(home: home, now: now)
        } catch {
            print("  ✗ \(error)")
            throw ExitCode.failure
        }
        guard let record = catalog.record(named: EstateCatalog.defaultName) else { return }
        let estateFiles = record.ownedFileURLs + [record.legacyEncryptionOptOutURL]

        guard DataRetention.estateExists(databaseURL: record.databaseURL) else { return }

        let flag: DataRetention.ExistingDbChoice? =
            reuseDb ? .reuse : (replaceDb ? .replace : nil)
        let decision = DataRetention.decideExistingDb(
            flag: flag,
            yes: yes,
            interactive: isatty(STDIN_FILENO) != 0,
            choose: {
                print("\nAn existing MOOTx01 estate was found at \(record.directory.path).")
                print("Reuse it, or replace it with a fresh one? [reuse/replace] (reuse): ", terminator: "")
                return readLine()?.trimmingCharacters(in: .whitespaces).lowercased() == "replace"
            },
            confirm: {
                print("WARNING: replacing DESTROYS the current default estate and moot-mgr history.")
                print("They will be moved to \(DataRetention.trashName) (recoverable until you empty it).")
                print("Type 'yes' to confirm: ", terminator: "")
                return readLine()?.trimmingCharacters(in: .whitespaces) == "yes"
            }
        )

        switch decision {
        case let .untouched(reason):
            print("  ⓘ \(reason)")
        case .aborted:
            print("Aborted — nothing was installed or removed.")
            throw ExitCode.failure
        case .reuse:
            stopResidentServices(homeDirectory: home)
            do {
                try await ReusedEstateAdoption.adopt(record: record, catalog: &catalog, configurationDirectory: configuration)
                print("  ✓ Existing estate adopted as the default estate; moot-mgr history reset.")
            } catch {
                print("  ✗ Could not adopt the existing estate: \(error)")
                throw ExitCode.failure
            }
        case .replace:
            stopResidentServices(homeDirectory: home)
            do {
                try DataRetention.applyReplace(estateFiles: estateFiles, configurationDirectory: configuration)
                try catalog.activate(name: record.name)
                print("  ✓ Previous estate moved to \(DataRetention.trashName); a fresh estate will be created on first serve.")
            } catch {
                print("  ✗ Could not replace the estate: \(error)")
                throw ExitCode.failure
            }
        }
    }

    /// Boot the resident daemon and management console out of launchd so no
    /// process holds the estate/stats stores open while they move to the
    /// Trash. The install flow re-registers both later (unless --no-daemon /
    /// --no-manager), so this is a restart, not a teardown.
    private func stopResidentServices(homeDirectory home: URL) {
        #if os(macOS)
        LaunchAgent.uninstallDaemon(homeDirectory: home)
        LaunchAgent.uninstall(homeDirectory: home)
        #endif
    }
}
