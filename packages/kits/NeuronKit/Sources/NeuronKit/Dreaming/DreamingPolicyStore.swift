// DreamingPolicyStore.swift
//
// The persistence seam for `DreamingPolicy` (DreamingPolicy.swift), the bandit and the daemon's state.

import Foundation

/// Persistence seam for the dreaming policy and bandit state
/// (estate-manifest meta keys, NEURONKIT_SPEC § 10.1).
///
/// The daemon never touches the manifest directly (B-1). It loads and
/// saves the policy and bandit through this protocol. The production adapter
/// `EstateManifestPolicyStore` binds these methods to the estate manifest.
/// An in-memory store serves tests and hosts that do not persist.
///
/// The bandit methods have default no-op implementations so existing
/// conformers (e.g. `InMemoryDreamingPolicyStore`) need no changes.
public protocol DreamingPolicyStore: Sendable {

    /// Load the persisted policy, or `nil` if none has been saved (the
    /// daemon then falls back to `DreamingPolicy.default`).
    func loadPolicy() async throws -> DreamingPolicy?

    /// Persist the policy. Subsequent `loadPolicy()` calls return it.
    func savePolicy(_ policy: DreamingPolicy) async throws

    /// Load the persisted bandit state, or `nil` if none has been saved (the
    /// daemon then starts with a fresh uniform-prior bandit).
    func loadBandit() async throws -> SolverBandit?

    /// Persist the bandit state. The daemon calls this after each cycle.
    /// Persistence is the caller's responsibility per spec; the default
    /// implementation is a no-op (in-memory only, lost on restart).
    func saveBandit(_ bandit: SolverBandit) async throws

    /// Load the persisted daemon cycle state, or `nil` if none has been saved
    /// (the daemon then starts from its in-memory defaults). Loaded once on
    /// `loadPersistedPolicy()` so a restart continues from the prior run's
    /// idempotency/cycle memory.
    func loadDaemonState() async throws -> DreamingDaemonState?

    /// Persist the daemon cycle state. The daemon calls this after a cycle
    /// that changed the state.
    /// The default implementation is a no-op (in-memory only, lost on restart);
    /// the manifest-backed store overrides it to persist across restarts.
    func saveDaemonState(_ state: DreamingDaemonState) async throws
}
