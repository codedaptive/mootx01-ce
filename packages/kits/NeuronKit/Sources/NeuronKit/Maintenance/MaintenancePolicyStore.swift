// MaintenancePolicyStore.swift
//
// The persistence seam for `MaintenancePolicy` (MaintenancePolicy.swift) and the daemon's state.

import Foundation

/// Persistence seam for the maintenance policy (estate-manifest meta keys,
/// NEURONKIT_SPEC § 10.1).
///
/// The daemon never touches the manifest directly (B-1). It loads and
/// saves the policy through this protocol. `EstateManifestMaintenancePolicyStore`
/// binds these methods to the estate manifest. An in-memory store serves tests.
public protocol MaintenancePolicyStore: Sendable {

    /// Load the persisted policy, or `nil` if none has been saved (the
    /// daemon then falls back to `MaintenancePolicy.default`).
    func loadPolicy() async throws -> MaintenancePolicy?

    /// Persist the policy. Subsequent `loadPolicy()` calls return it.
    func savePolicy(_ policy: MaintenancePolicy) async throws

    /// Load the persisted daemon cycle state, or `nil` if none has been saved
    /// (the daemon then starts from its in-memory defaults). Loaded once on
    /// `loadPersistedPolicy()` so a restart continues from the prior run's
    /// idempotency/cycle memory.
    func loadDaemonState() async throws -> MaintenanceDaemonState?

    /// Persist the daemon cycle state. The daemon calls this after each cycle.
    /// The default implementation is a no-op (in-memory only, lost on restart);
    /// the manifest-backed store overrides it to persist across restarts.
    func saveDaemonState(_ state: MaintenanceDaemonState) async throws
}
