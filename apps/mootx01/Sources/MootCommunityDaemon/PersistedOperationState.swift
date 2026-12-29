// PersistedOperationState.swift
// The operation-state.json sidecar: an in-progress or cancelled lifecycle operation (CORE-03).

/// Durable record of an in-progress or recently-completed lifecycle operation.
///
/// Written by `estate_cancel` so that the operation state survives a daemon
/// restart (CORE-03: queryable after reconnect). A new coordinator instance
/// reads this file to reconstruct the in-progress state without re-opening or
/// re-verifying the estate.
///
/// Design: one file, one active operation at a time.
public struct PersistedOperationState: Codable, Sendable {

    /// Lifecycle operation kinds the coordinator persists.
    public enum Kind: String, Codable, Sendable {
        /// A migration is in progress.
        case migrating
        /// The operation was cancelled; the `resumable` field says whether
        /// it may be restarted with the same planID/choiceID.
        case cancelled
    }

    public var kind: Kind

    /// The stable UUID for this operation instance.
    /// Returned as `MigrationProgress.operationID` or `OperationIDArguments.operationID`.
    public var operationID: String

    /// The migration plan UUID (set for `.migrating` and its `.cancelled` form).
    public var planID: String

    /// Units completed so far (0-based; increases as migration advances).
    public var completedUnits: Int

    /// Total expected units (fixed at operation creation; bounded).
    public var totalUnits: Int

    /// Estate UUID, carried so inspect can return a full EstateSummary without
    /// needing to re-open the estate.
    public var estateID: String

    /// Estate name (from metadata file at operation-start time).
    public var estateName: String

    /// Source schema version string (e.g. "1.0").
    public var sourceVersion: String

    /// Target schema version string (e.g. "1.1").
    public var targetVersion: String

    /// For `.cancelled` kind: whether the operation may be restarted.
    /// Always `true` for an interrupted migration (plan is still valid);
    /// `false` once the migration has committed.
    public var resumable: Bool

    public init(
        kind: Kind,
        operationID: String,
        planID: String,
        completedUnits: Int,
        totalUnits: Int,
        estateID: String,
        estateName: String,
        sourceVersion: String,
        targetVersion: String,
        resumable: Bool
    ) {
        self.kind = kind
        self.operationID = operationID
        self.planID = planID
        self.completedUnits = completedUnits
        self.totalUnits = totalUnits
        self.estateID = estateID
        self.estateName = estateName
        self.sourceVersion = sourceVersion
        self.targetVersion = targetVersion
        self.resumable = resumable
    }
}
