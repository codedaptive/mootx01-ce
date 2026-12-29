// FederationStateActor+FedTables.swift
//
// The Federation side-table names.

extension FederationStateActor {
    // MARK: - _fed_sync_meta side table

    /// Row-grain HLC side table. Internal so tests
    /// can reach it through `@testable import`.
    static let fedSyncMetaTable = "_fed_sync_meta"

    /// Per-column HLC side table for fieldLevelLWW.
    static let fedSyncMetaColsTable = "_fed_sync_meta_cols"

    /// Schema-skew hold queue. Spelled once, by the public
    /// `FederationSyncEngine.pendingSkewTable`.
    static let fedPendingSkewTable = FederationSyncEngine.pendingSkewTable

    /// Persistent estate Ed25519 identity (I-8), one row.
    static let fedIdentityTable = "_fed_identity"

    /// Durable outbox (FedOutboxStore): written at observe time, deleted once
    /// every peer accepted the batch. Spelled once, by the public
    /// `FederationSyncEngine.outboxTable`.
    static let fedOutboxTable = FederationSyncEngine.outboxTable

    /// Paired-peer registry, one row per peer, so pairing survives a restart.
    /// Revoke and key rotation are not implemented (SPEC §B-7 defers them).
    static let fedPeersTable = "_fed_peers"
}
