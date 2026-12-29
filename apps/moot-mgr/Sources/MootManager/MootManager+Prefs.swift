// MootManager+Prefs.swift
//
// The prefs sidecar beside the stats store.

import Foundation
import MootProductIdentity
import OSLog
import ObserverSink
import PersistenceKit
import AriaLexiconLib
import CognitionKit
import LatticeLib

extension MootManager {
    // MARK: - Prefs sidecar persistence

    /// Sidecar file path for the persisted prefs (`ManagerPrefs`), alongside the stats store.
    ///
    /// The filename is derived from the store filename stem (e.g. `moot-mgr.sqlite`
    /// → `moot-mgr-prefs.json`) so that two manager instances whose stores live in
    /// the same parent directory do not share the same prefs file. The manager owns
    /// the directory and therefore the sidecar file.
    private var prefsURL: URL {
        let storeName = config.storeURL.deletingPathExtension().lastPathComponent
        return config.storeURL
            .deletingLastPathComponent()
            .appendingPathComponent("\(storeName)-prefs.json", isDirectory: false)
    }

    /// Change the persisted prefs: read the sidecar, apply `change`, write it back,
    /// so writing one key keeps the others.
    ///
    /// A best-effort write: logs on failure but does not throw. The in-process
    /// value is authoritative for the current run; persistence is for restart
    /// survival. Format: `ManagerPrefs`.
    func persistPrefs(_ change: (inout ManagerPrefs) -> Void) {
        var prefs = ManagerPrefs.decode(try? Data(contentsOf: prefsURL))
        change(&prefs)
        do {
            try prefs.encoded().write(to: prefsURL, options: .atomic)
        } catch {
            logger.error("MootManager: failed to persist prefs: \(error)")
        }
    }

    /// Load the persisted prefs from the sidecar JSON file. An absent file
    /// (first start, or the file was removed) or unreadable keys give nil keys;
    /// a non-positive window reads as nil. Called once in `start()` after the
    /// store opens.
    func loadPersistedPrefs() -> ManagerPrefs {
        let prefs = ManagerPrefs.decode(try? Data(contentsOf: prefsURL))
        if let window = prefs.retentionWindow {
            logger.info("MootManager: restored retention override from prefs: \(window)s")
        }
        return prefs
    }
}
