// MaintenancePolicyStore+DaemonStateDefaults.swift
//
// The default daemon-state load and save of `MaintenancePolicyStore` (MaintenancePolicyStore.swift).

import Foundation

public extension MaintenancePolicyStore {
    /// Default: no daemon state persisted (returns nil, start fresh each run).
    func loadDaemonState() async throws -> MaintenanceDaemonState? { nil }
    /// Default: discard — production hosts override to persist across restarts.
    func saveDaemonState(_ state: MaintenanceDaemonState) async throws {}
}
