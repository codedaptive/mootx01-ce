// RowState+Cluster.swift

import Foundation

extension RowState {
    /// The exclusive upper bound (in raw 6-bit state space, 0–63) of
    /// the active cluster (A): every defined active state — active=0,
    /// pending=1, contested=2, accepted=3 — has a raw strictly below
    /// this value, and every retired state (cluster B from 16, cluster
    /// C from 32) has a raw at or above it. It is exactly the cluster-B
    /// floor (`superseded`.rawValue == 16), which the scale-gapped
    /// layout fixes so that "raw < bound" is equivalent to
    /// `cluster(ofRawState:)?.isActive == true` for every defined raw.
    ///
    /// This is the single named boundary a storage-layer predicate uses
    /// to select the active set on the persisted 6-bit state field
    /// (e.g. SQL `WHERE g_state_cluster < activeClusterUpperBoundRaw`),
    /// where it cannot call `cluster(ofRawState:)`. Code paths that hold
    /// a decoded raw must prefer `cluster(ofRawState:)?.isActive`; this
    /// constant exists so the predicate that cannot call a function
    /// still derives from the same automaton, never a bare magic number.
    public static let activeClusterUpperBoundRaw: UInt8 = RowState.superseded.rawValue

    /// The lifecycle cluster this state belongs to, computed by the
    /// canonical `(raw >> 4) & 0x3` shift-and-mask. Cluster A is the
    /// currently-believed/active partition; clusters B and C are
    /// retired. This is the single source of the active/retired
    /// partition — consumers must not re-derive it from a raw-value
    /// boundary.
    public var cluster: RowStateCluster {
        // Boundaries 0/16/32 make the cluster a pure shift-and-mask;
        // every defined raw maps into 0...2, so force-unwrap is total.
        RowStateCluster(rawValue: (rawValue >> 4) & 0x3)!
    }

    /// `true` when this state is in the believed/active cluster (A).
    /// Equivalent to `cluster.isActive`; provided for call sites that
    /// only need the active/retired bit.
    public var isActiveCluster: Bool { cluster.isActive }

    /// Classify a raw 6-bit state value (as stored in adjective-bitmap
    /// bits 0–5) into its lifecycle cluster, or `nil` if `raw` is not
    /// one of the ten defined scale-gapped states. Callers reading the
    /// state field out of a persisted bitmap use this to derive the
    /// active/retired partition from the same automaton the rest of
    /// the system uses, rather than a hand-rolled boundary.
    public static func cluster(ofRawState raw: UInt8) -> RowStateCluster? {
        RowState(rawValue: raw)?.cluster
    }
}
