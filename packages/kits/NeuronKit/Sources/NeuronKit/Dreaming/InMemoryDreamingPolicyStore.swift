// InMemoryDreamingPolicyStore.swift
//
// The in-memory `DreamingPolicyStore` (DreamingPolicyStore.swift).

import Foundation

/// In-memory `DreamingPolicyStore` for tests and for hosts that do not
/// persist policy across process restarts. Actor-isolated so concurrent
/// load/save from the daemon actor and a host are race-free.
///
/// Stores policy, bandit state, and daemon cycle state in memory; all are
/// lost when the actor is deallocated. Production hosts override the protocol
/// to write to the estate manifest for cross-restart persistence.
/// This implementation stores daemon state so tests can exercise the full
/// save/load round-trip without a live estate.
public actor InMemoryDreamingPolicyStore: DreamingPolicyStore {

    private var stored: DreamingPolicy?
    private var storedBandit: SolverBandit?
    private var storedDaemonState: DreamingDaemonState?

    /// Create an empty store, or seed it with an initial policy.
    public init(_ initial: DreamingPolicy? = nil) {
        self.stored = initial
    }

    public func loadPolicy() async throws -> DreamingPolicy? { stored }

    public func savePolicy(_ policy: DreamingPolicy) async throws {
        stored = policy
    }

    public func loadBandit() async throws -> SolverBandit? { storedBandit }

    public func saveBandit(_ bandit: SolverBandit) async throws {
        storedBandit = bandit
    }

    /// Persist daemon cycle state in memory. The stored state is returned by
    /// subsequent `loadDaemonState()` calls so tests can verify the full
    /// save/load round-trip.
    public func saveDaemonState(_ state: DreamingDaemonState) async throws {
        storedDaemonState = state
    }

    /// Return the previously saved daemon cycle state, or `nil` if none has
    /// been saved since this store was created.
    public func loadDaemonState() async throws -> DreamingDaemonState? {
        storedDaemonState
    }
}
