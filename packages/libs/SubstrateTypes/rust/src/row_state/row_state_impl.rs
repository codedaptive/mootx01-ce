use super::{RowState, RowStateCluster};

impl RowState {
    /// The exclusive upper bound (in raw 6-bit state space, 0..=63) of
    /// the active cluster (A): every defined active state — Active=0,
    /// Pending=1, Contested=2, Accepted=3 — has a raw strictly below
    /// this value, and every retired state (cluster B from 16, cluster
    /// C from 32) has a raw at or above it. It is exactly the cluster-B
    /// floor (`Superseded as u8 == 16`), which the scale-gapped layout
    /// fixes so that `raw < bound` is equivalent to
    /// `cluster_of_raw_state(raw).is_some_and(|c| c.is_active())` for
    /// every defined raw.
    ///
    /// This is the single named boundary a storage-layer predicate uses
    /// to select the active set on the persisted 6-bit state field
    /// (e.g. SQL `WHERE g_state_cluster < ACTIVE_CLUSTER_UPPER_BOUND_RAW`),
    /// where it cannot call `cluster_of_raw_state`. Code paths that hold
    /// a decoded raw must prefer `cluster_of_raw_state(raw)`; this
    /// constant exists so the predicate that cannot call a function
    /// still derives from the same automaton, never a bare magic number.
    pub const ACTIVE_CLUSTER_UPPER_BOUND_RAW: u8 = RowState::Superseded as u8;

    /// Construct from a raw u8, returning None if the value is not
    /// one of the ten cookbook §2.3 scale-gapped raws.
    pub fn from_raw(raw: u8) -> Option<Self> {
        match raw {
            0 => Some(Self::Active),
            1 => Some(Self::Pending),
            2 => Some(Self::Contested),
            3 => Some(Self::Accepted),
            16 => Some(Self::Superseded),
            17 => Some(Self::Decayed),
            18 => Some(Self::Withdrawn),
            19 => Some(Self::Expired),
            32 => Some(Self::Rejected),
            33 => Some(Self::Tombstoned),
            _ => None,
        }
    }

    /// The lifecycle cluster this state belongs to, computed by the
    /// canonical `(raw >> 4) & 0x3` shift-and-mask. Cluster A is the
    /// currently-believed/active partition; clusters B and C are
    /// retired. This is the single source of the active/retired
    /// partition — consumers must not re-derive it from a raw-value
    /// boundary.
    pub fn cluster(self) -> RowStateCluster {
        // Boundaries 0/16/32 make the cluster a pure shift-and-mask;
        // every defined raw maps into 0..=2.
        match ((self as u8) >> 4) & 0x3 {
            0 => RowStateCluster::A,
            1 => RowStateCluster::B,
            _ => RowStateCluster::C,
        }
    }

    /// `true` when this state is in the believed/active cluster (A).
    pub fn is_active_cluster(self) -> bool {
        self.cluster().is_active()
    }

    /// Classify a raw 6-bit state value (as stored in adjective-bitmap
    /// bits 0–5) into its lifecycle cluster, or `None` if `raw` is not
    /// one of the ten defined scale-gapped states. Callers reading the
    /// state field out of a persisted bitmap use this to derive the
    /// active/retired partition from the same automaton the rest of
    /// the system uses, rather than a hand-rolled boundary.
    pub fn cluster_of_raw_state(raw: u8) -> Option<RowStateCluster> {
        Self::from_raw(raw).map(Self::cluster)
    }
}
