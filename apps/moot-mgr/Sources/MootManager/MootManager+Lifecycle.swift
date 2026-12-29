// MootManager+Lifecycle.swift
//
// Opening and closing the stats store.

import Foundation
import MootProductIdentity
import OSLog
import ObserverSink
import PersistenceKit
import AriaLexiconLib
import CognitionKit
import LatticeLib

extension MootManager {
    // MARK: - Lifecycle

    /// Creates the store's parent directory if needed (the manager owns the
    /// file; the operator does not pre-create it), constructs the `StatsStore`,
    /// and calls `open()` which seeds the control rows.
    public func start() async throws {
        // Ensure the parent directory exists. The manager owns its store file;
        // it is responsible for creating the directory tree.
        let parent = config.storeURL.deletingLastPathComponent()
        // Restrict the stats store directory to the owning user (applied when the
        // directory is first created): SQLite WAL/SHM files land here and must not
        // be readable by other local users.
        try FileManager.default.createDirectory(
            at: parent,
            withIntermediateDirectories: true,
            attributes: [.posixPermissions: 0o700]
        )

        let store = try StatsStore(url: config.storeURL)
        try await store.open()
        self.store = store
        // Restore the persisted prefs so the retention override and the topology
        // default view survive restart. The sidecar lives alongside the stats store.
        // A key that is absent or unreadable restores nothing: the configured
        // retention and the fallback view apply (the expected first-start state).
        let prefs = loadPersistedPrefs()
        retentionOverride = prefs.retentionWindow
        topologyDefaultView = TopologyDefaultView.resolve(prefs.topologyDefaultView)
        logger.info("MootManager started; store at \(self.config.storeURL.path)")
    }

    /// Close the store cleanly. Idempotent.
    public func stop() async {
        await store?.close()
        store = nil
    }
}
