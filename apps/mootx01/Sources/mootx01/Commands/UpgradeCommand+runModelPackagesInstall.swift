// UpgradeCommand+runModelPackagesInstall.swift
//
// The model package install estate step.

import Foundation
import GeniusLocusKit

extension UpgradeCommand {
    /// Install every `default` package of the shipped models manifest
    /// (`models.json` in the installed share, `ModelsManifest.defaultURL`) whose package is absent or was
    /// placed from another tarball, and write its `fact_extraction` keys
    /// (`ModelPackageInstaller.installDefaults`), into the settings directory
    /// `serve` reads (the configuration directory for a registered estate,
    /// the estate's own directory for a transient one). It runs before the
    /// template fact re-projection, so a newly installed finder package's
    /// library re-projects in the same upgrade. It never opens the estate. With
    /// no manifest shipped it reports so and passes.
    ///
    /// Returns `true` when every package installed, was already installed, or
    /// is for a runtime this port does not run.
    func runModelPackagesInstall(estate: EstateRecord) async -> Bool {
        let settingsDirectory = estate.kind == .registered ? EstateCatalog.configurationDirectory : estate.directory
        guard let executable = ModelsCommand.executableURL() else {
            print("  ✗ model packages: the mootx01 executable could not be resolved")
            return false
        }
        let (succeeded, lines) = await ModelsCommand.installShippedDefaults(settingsDirectory: settingsDirectory,
                                                                            executableURL: executable)
        for line in lines { print("  \(line)") }
        return succeeded
    }
}
