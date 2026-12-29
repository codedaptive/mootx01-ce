// DataRetention+Removal.swift
//
// Removal actions: uninstall and reinstall move user data to the Trash.

import Foundation

extension DataRetention {
    /// Uninstall removal: every existing owned file of an externally
    /// registered estate moves to the Trash, followed by the whole controlled
    /// configuration directory (catalog, in-tree estates, manager store, and
    /// config). Unrelated siblings in an external estate's directory remain.
    public static func trashDataDirectory(
        _ configurationDirectory: URL,
        registeredEstateFiles: [URL],
        using move: Mover = systemTrash
    ) throws {
        for url in uninstallTrashTargets(
            configurationDirectory: configurationDirectory,
            registeredEstateFiles: registeredEstateFiles
        ) {
            try move(url)
        }
    }

    /// Existing external owned files, followed by the controlled
    /// configuration directory. Paths are deduplicated without resolving
    /// symlinks: the catalog-owned directory entry is the deletion boundary.
    static func uninstallTrashTargets(
        configurationDirectory: URL,
        registeredEstateFiles: [URL]
    ) -> [URL] {
        let fm = FileManager.default
        let configuration = configurationDirectory.standardizedFileURL
        var targets = Dictionary(grouping: registeredEstateFiles
            .map(\.standardizedFileURL)
            .filter { fm.fileExists(atPath: $0.path) }
            .filter { !contains($0, in: configuration) }, by: \.path)
            .compactMap(\.value.first)
            .sorted { $0.path < $1.path }
        if fm.fileExists(atPath: configuration.path) {
            targets.append(configuration)
        }
        return targets
    }

    /// Existing external owned files shown before destructive confirmation.
    public static func externalEstateFiles(
        configurationDirectory: URL,
        registeredEstateFiles: [URL]
    ) -> [URL] {
        uninstallTrashTargets(
            configurationDirectory: configurationDirectory,
            registeredEstateFiles: registeredEstateFiles
        ).filter { $0.standardizedFileURL != configurationDirectory.standardizedFileURL }
    }

    private static func contains(_ child: URL, in ancestor: URL) -> Bool {
        let childParts = child.pathComponents
        let ancestorParts = ancestor.pathComponents
        return childParts.count >= ancestorParts.count
            && Array(childParts.prefix(ancestorParts.count)) == ancestorParts
    }

    /// Reinstall 'reuse': the existing estate stays where it is; the
    /// moot-mgr history store is trashed so the dashboard's estate registry
    /// rebuilds from what the daemon actually serves. The caller
    /// (`ReusedEstateAdoption.adopt`) opens the estate first, then makes it
    /// the catalog's active record.
    public static func applyReuse(
        configurationDirectory: URL, using move: Mover = systemTrash
    ) throws {
        try trashManagerStore(in: configurationDirectory, using: move)
    }

    /// Reinstall 'replace': every file of the estate (the record's owned
    /// files plus the legacy `no-encrypt` marker, which would otherwise
    /// downgrade the NEXT estate to plaintext) and the moot-mgr store move to
    /// the Trash; the estate directory stays and a fresh database is created
    /// in it on first serve. Other estates are untouched — they are addressed
    /// by `mootx01 db`, not by the install flow.
    public static func applyReplace(
        estateFiles: [URL], configurationDirectory: URL, using move: Mover = systemTrash
    ) throws {
        let fm = FileManager.default
        for url in estateFiles where fm.fileExists(atPath: url.path) {
            try move(url)
        }
        try trashManagerStore(in: configurationDirectory, using: move)
    }

    /// Move the moot-mgr history store to the Trash if present. The manager
    /// recreates an empty store on next start, so this is the "reset
    /// registration" primitive the reuse and replace branches share.
    private static func trashManagerStore(
        in configurationDirectory: URL, using move: Mover
    ) throws {
        let mgr = managerStoreDirectory(in: configurationDirectory)
        if FileManager.default.fileExists(atPath: mgr.path) {
            try move(mgr)
        }
    }
}
