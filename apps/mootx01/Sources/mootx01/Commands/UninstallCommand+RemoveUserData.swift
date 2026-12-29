// UninstallCommand+RemoveUserData.swift
//
// UninstallCommand.removeUserData: offer, confirm and trash the configuration directory.

import ArgumentParser
import Foundation
import GeniusLocusKit
import MootInstallerCore

extension UninstallCommand {
    func removeUserData() throws {
        let dataDir = EstateCatalog.configurationDirectory
        let records = (try? EstateCatalog.load())?.records ?? []
        let defaultRecord = records.first { $0.name == EstateCatalog.defaultName }
        let registeredEstateFiles = records.flatMap(Self.registeredEstateFiles(of:))
        let externalEstateFiles = DataRetention.externalEstateFiles(
            configurationDirectory: dataDir,
            registeredEstateFiles: registeredEstateFiles
        )
        guard let inventory = DataRetention.dataInventory(
            defaultDatabaseURL: defaultRecord?.databaseURL,
            namedDatabaseURLs: records.filter { $0.name != EstateCatalog.defaultName }.map(\.databaseURL),
            configurationDirectory: dataDir)
        else { return }

        func printExternalEstateFiles() {
            guard !externalEstateFiles.isEmpty else { return }
            print("  External registered estate files:")
            for file in externalEstateFiles {
                print("    \(file.path)")
            }
        }

        let decision = DataRetention.decideDataRemoval(
            purge: purge,
            yes: yes,
            interactive: isatty(STDIN_FILENO) != 0,
            offer: {
                print("\nYour data is still in place at \(dataDir.path):")
                print("  \(inventory)")
                printExternalEstateFiles()
                print("Remove it too? [y/N]: ", terminator: "")
                return PromptAnswer(yesNo: readLine() ?? "") == .yes
            },
            confirm: {
                print("WARNING: this DESTROYS all MOOTx01 memory data (\(inventory)).")
                printExternalEstateFiles()
                print("It will be moved to \(DataRetention.trashName) (recoverable until you empty it).")
                print("Type 'yes' to confirm: ", terminator: "")
                return readLine()?.trimmingCharacters(in: .whitespaces) == "yes"
            }
        )

        switch decision {
        case let .leave(reason):
            print("  ⓘ \(reason): \(dataDir.path)")
        case .aborted:
            print("Aborted — data left in place: \(dataDir.path)")
            throw ExitCode.failure
        case .trash:
            do {
                try DataRetention.trashDataDirectory(
                    dataDir,
                    registeredEstateFiles: registeredEstateFiles
                )
                print("  ✓ All registered estate data moved to \(DataRetention.trashName).")
            } catch {
                print("  ✗ Could not move all registered estate data to \(DataRetention.trashName): \(error)")
                print("    Some data may remain in place; the catalog move is attempted only after every external estate moves.")
                throw ExitCode.failure
            }
        }
    }
}
