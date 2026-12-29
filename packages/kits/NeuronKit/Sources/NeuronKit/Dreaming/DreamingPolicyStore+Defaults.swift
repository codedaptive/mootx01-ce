// DreamingPolicyStore+Defaults.swift
//
// The default bandit and daemon-state load and save of `DreamingPolicyStore` (DreamingPolicyStore.swift).

import Foundation

public extension DreamingPolicyStore {
    /// Default: no bandit state persisted (returns nil, start fresh each run).
    func loadBandit() async throws -> SolverBandit? { nil }
    /// Default: discard — production hosts override to persist across restarts.
    func saveBandit(_ bandit: SolverBandit) async throws {}
    /// Default: no daemon state persisted (returns nil, start fresh each run).
    func loadDaemonState() async throws -> DreamingDaemonState? { nil }
    /// Default: discard — production hosts override to persist across restarts.
    func saveDaemonState(_ state: DreamingDaemonState) async throws {}
}
