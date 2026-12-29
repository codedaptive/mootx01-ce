// DerivationSyncStorage+CheckpointWAL.swift
//
// Forwards the WAL checkpoint so the wrapped backend runs its own checkpoint
// and the caller gets its result (and its error); the protocol default
// answers `WalCheckpointResult.noWAL`.

import PersistenceKit

extension DerivationSyncStorage {
    /// The base's checkpoint, run in `mode`, and its result.
    public func checkpointWAL(mode: WalCheckpointMode) async throws -> WalCheckpointResult {
        try await base.checkpointWAL(mode: mode)
    }
}
