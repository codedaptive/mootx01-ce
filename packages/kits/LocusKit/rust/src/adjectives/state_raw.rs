use super::State;

impl State {
    pub fn raw_value(self) -> i64 {
        self as i64
    }

    /// Decode from a raw i64. Returns `State::Rejected` for every undeclared
    /// raw: the reserved per-cluster gaps, values above 63 and negatives.
    /// Rejected is in Cluster C, outside the believed set, so the typed decoder
    /// never reads a row with an undeclared state as current belief. The recall
    /// filters in `bitmap_evaluator.rs` read the same way: a cluster filter admits
    /// only the declared raws of its cluster, so an undeclared raw in 4–15 is in no
    /// cluster and is not currently believed (LOCUSKIT_SPEC § B-8c). Declared raws decode
    /// to themselves. Cookbook §2.3 scale-gapped raws.
    pub fn from_raw(v: i64) -> State {
        match v {
            // Cluster A
            0 => State::Active,
            1 => State::Pending,
            2 => State::Contested,
            3 => State::Accepted,
            // Cluster B
            16 => State::Superseded,
            17 => State::Decayed,
            18 => State::Withdrawn,
            19 => State::Expired,
            // Cluster C
            32 => State::Rejected,
            33 => State::Tombstoned,
            // Any other value, including the reserved per-cluster gaps, fails
            // closed to Rejected. Tombstoned is not the fallback: the consuming
            // kits read it as an erased row, so an undeclared row would present
            // as deleted rather than as refused.
            _ => State::Rejected,
        }
    }

    /// `true` if this state is in Cluster A (currently believed) per
    /// cookbook §2.3: Active, Pending, Contested, Accepted. Used by Bundle A
    /// materialization (§11.5 active centroid) and any recall path that wants the
    /// "currently believed" set.
    pub fn is_cluster_a(self) -> bool {
        matches!(
            self,
            State::Active | State::Pending | State::Contested | State::Accepted
        )
    }
}
