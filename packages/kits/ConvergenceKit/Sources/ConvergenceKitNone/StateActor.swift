// StateActor.swift
//
// NoSyncEngine's enabled flag and manifest, serialised in one actor.

import ConvergenceKit

actor StateActor {
    private(set) var isEnabled: Bool = false
    private var manifest: SyncManifest?

    func enable(manifest: SyncManifest) throws {
        if isEnabled { throw SyncError.alreadyEnabled }
        self.manifest = manifest
        self.isEnabled = true
    }

    func disable() {
        isEnabled = false
        manifest = nil
    }

    var currentState: SyncState {
        if let m = manifest, isEnabled {
            return .enabled(zone: m.zoneIdentifier, lastPushAt: nil, lastPullAt: nil)
        }
        return .disabled
    }
}
