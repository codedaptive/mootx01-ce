// CloudKitStateActor+SecretSync.swift
//
// `secretSyncPolicyStore()` and `secretSyncFreshnessTransport()`: the SecretSync
// control actors `enable` builds, refused while the engine is not enabled.

import Foundation
import ConvergenceKit
import PersistenceKit
import SubstrateTypes

extension CloudKitStateActor {
    func secretSyncPolicyStore() throws -> SecretSyncCloudKitPolicyStore {
        guard isEnabled, let store = _secretSyncPolicyStore else {
            throw SyncError.notEnabled
        }
        return store
    }

    func secretSyncFreshnessTransport() throws
        -> SecretSyncFreshnessTransport
    {
        guard isEnabled, let transport = _secretSyncFreshnessTransport else {
            throw SyncError.notEnabled
        }
        return transport
    }
}
