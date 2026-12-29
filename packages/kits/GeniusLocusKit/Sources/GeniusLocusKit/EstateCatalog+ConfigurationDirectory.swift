// EstateCatalog+ConfigurationDirectory.swift
//
// The configuration directory, its test seams and the paths derived from it.
// Part of the estate catalog; the overview is in EstateCatalog.swift.

import Foundation
import MootProductIdentity
import OSLog
import Synchronization

extension EstateCatalog {

    /// The catalog file name inside the configuration directory.
    public static let fileName = EstateCatalogNames.catalogFile

    /// The product's folder name under Application Support, from the one
    /// central spelling in MootProductIdentity.
    public static var productIdentifier: String { MootProductIdentity.Storage.applicationSupportFolder }

    /// The name of the primary estate, the one `install` registers first.
    public static let defaultName = EstateCatalogNames.defaultEstate

    /// The configuration directory: where `estatecatalog.json` lives.
    /// `<home>/Library/Application Support/<productIdentifier>`, fixed for the
    /// life of the install. The home is the process family's
    /// (`MootProductIdentity.Storage.processHome`): the user's home for the
    /// unsandboxed CLI family, the group container for the sandboxed app
    /// family, so each family shares one catalog and neither can see the
    /// other's (DECISION_INSTALL_TAKEOVER_2026-09-08). Tests redirect it
    /// through the two test seams below, the task scope first, then the
    /// process-wide override; nothing else can.
    public static var configurationDirectory: URL {
        if let scoped = scopedConfigurationDirectory { return scoped }
        if let override = configurationDirectoryOverride { return override }
        return MootProductIdentity.Storage.configurationDirectory
    }

    /// Test seam only: the configuration directory for the current task and
    /// the child tasks it creates, set with
    /// `EstateCatalog.$scopedConfigurationDirectory.withValue(url) { … }`.
    /// It wins over `configurationDirectoryOverride`. Being a task-local
    /// value, it is invisible to every other task, so tests that each scope
    /// their own directory can run in parallel without seeing each other's
    /// catalog or reaching the real one. A detached task does not inherit it.
    /// Import with `@_spi(Testing) import GeniusLocusKit`.
    @_spi(Testing) @TaskLocal
    public static var scopedConfigurationDirectory: URL?

    /// Guards the process-wide override. Reads and writes are atomic; the
    /// override itself is still shared by the whole process.
    private static let overrideStorage = Mutex<URL?>(nil)

    /// Test seam only: a process-wide configuration directory, read when no
    /// task scope is set. Every task in the process sees it, so suites that
    /// assign it must not run in parallel with each other; prefer
    /// `$scopedConfigurationDirectory`, which needs no serialization.
    /// Production code cannot point the catalog anywhere but the platform
    /// directory. Import with `@_spi(Testing) import GeniusLocusKit`.
    @_spi(Testing)
    public static var configurationDirectoryOverride: URL? {
        get { overrideStorage.withLock { $0 } }
        set { overrideStorage.withLock { $0 = newValue } }
    }

    /// The catalog file: `<configuration>/estatecatalog.json`.
    public static var catalogURL: URL {
        configurationDirectory.appendingPathComponent(fileName, isDirectory: false)
    }

    /// The default database location a fresh install records:
    /// `<configuration>/databases`.
    public static var initialDefaultLocation: URL {
        configurationDirectory.appendingPathComponent(EstateCatalogNames.databasesFolder, isDirectory: true).standardizedFileURL
    }
}
