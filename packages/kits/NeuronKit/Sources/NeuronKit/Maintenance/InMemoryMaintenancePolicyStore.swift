// InMemoryMaintenancePolicyStore.swift
//
// The in-memory `MaintenancePolicyStore` (MaintenancePolicyStore.swift).

import Foundation

/// In-memory `MaintenancePolicyStore` for tests and for hosts that do
/// not persist policy across process restarts. Actor-isolated so
/// concurrent load/save from the daemon actor and a host are race-free.
public actor InMemoryMaintenancePolicyStore: MaintenancePolicyStore {

    private var stored: MaintenancePolicy?

    /// Create an empty store, or seed it with an initial policy.
    public init(_ initial: MaintenancePolicy? = nil) {
        self.stored = initial
    }

    public func loadPolicy() async throws -> MaintenancePolicy? { stored }

    public func savePolicy(_ policy: MaintenancePolicy) async throws {
        stored = policy
    }
}
