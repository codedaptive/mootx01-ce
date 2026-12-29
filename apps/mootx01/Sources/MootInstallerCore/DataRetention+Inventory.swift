// DataRetention+Inventory.swift
//
// Filesystem inventory: what user data exists and where the manager store lives.

import Foundation

extension DataRetention {
    /// One-line inventory of what the uninstall confirmation destroys, so
    /// the user knows before typing yes. `nil` when there is no user data
    /// worth prompting about. The caller passes the catalog's view: the
    /// default estate's database URL and the named estates' database URLs;
    /// an estate counts only when its database file exists.
    public static func dataInventory(
        defaultDatabaseURL: URL?, namedDatabaseURLs: [URL], configurationDirectory: URL
    ) -> String? {
        let fm = FileManager.default
        guard fm.fileExists(atPath: configurationDirectory.path) else { return nil }
        let defaultEstate = defaultDatabaseURL.map { estateExists(databaseURL: $0) } ?? false
        let named = namedDatabaseURLs.filter { estateExists(databaseURL: $0) }.count
        let mgr = fm.fileExists(atPath: managerStoreDirectory(in: configurationDirectory)
            .appendingPathComponent("stats.sqlite").path)
        guard defaultEstate || named > 0 || mgr else { return nil }
        var parts: [String] = []
        if defaultEstate { parts.append("the default estate database") }
        if named > 0 { parts.append("\(named) named estate(s)") }
        if mgr { parts.append("the moot-mgr history database") }
        return parts.joined(separator: ", ")
    }

    /// True when an estate's database file exists at `databaseURL` (the
    /// catalog record's `databaseURL`).
    public static func estateExists(databaseURL: URL) -> Bool {
        FileManager.default.fileExists(atPath: databaseURL.path)
    }

    /// The moot-mgr history store directory (`<configuration>/moot-mgr`).
    /// The name is the manager's `ManagerConfig.storeSubdirectory`
    /// convention; the two binaries do not share a module, so the constant
    /// is mirrored here.
    public static func managerStoreDirectory(in configurationDirectory: URL) -> URL {
        configurationDirectory.appendingPathComponent("moot-mgr", isDirectory: true)
    }
}
