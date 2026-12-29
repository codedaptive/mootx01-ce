// LaunchAgent+ReportUninstallPreservation.swift
//
// Observes what uninstall would retain or remove.

import Foundation

extension LaunchAgent {
    /// Observe the preservation status of daemon configuration and estate data
    /// — pure filesystem inspection, no removal performed.
    ///
    /// Two artifact classes are deliberately distinct:
    /// - **Daemon configuration**: service artifacts (plist, bundle) — removed
    ///   on uninstall; `.retained` when still present after a dry-run or before
    ///   the physical launchctl step runs.
    /// - **Estate data**: Application Support database — user data; retained
    ///   across every uninstall; never removed here.
    ///
    /// - Parameters:
    ///   - homeDirectory: the user's home directory.
    ///   - estateDatabaseURL: the default estate's SQLite file as the estate
    ///     catalog names it (`EstateRecord.databaseURL`).
    /// - Returns: an `UninstallReport` naming what was observed.
    public static func reportUninstallPreservation(
        homeDirectory: URL,
        estateDatabaseURL: URL
    ) -> UninstallReport {
        let fm = FileManager.default
        // Daemon configuration: any owned artifact present means the config
        // class is present (retained until the physical removal step runs).
        let ownedPaths = DaemonBundle.ownedArtifactPaths(homeDirectory: homeDirectory)
        let configPresent = ownedPaths.contains { fm.fileExists(atPath: $0) }
        let configStatus: UninstallPreservation = configPresent ? .retained : .absent

        // Estate data: estate.sqlite plus its SQLite WAL sidecar files.
        let estateFile = estateDatabaseURL
        let estatePresent = fm.fileExists(atPath: estateFile.path)
            || fm.fileExists(atPath: estateFile.path + "-wal")
            || fm.fileExists(atPath: estateFile.path + "-shm")
        let estateStatus: UninstallPreservation = estatePresent ? .retained : .absent

        return UninstallReport(daemonConfiguration: configStatus, estateData: estateStatus)
    }
}
