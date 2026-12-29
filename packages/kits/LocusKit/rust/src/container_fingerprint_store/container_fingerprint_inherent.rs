use super::*;

impl ContainerFingerprint {
    /// OR-identity (zero element): all OR fields zero, AND field at the
    /// AND-identity (-1, all bits set). Starting value for fold operations.
    pub const ZERO: ContainerFingerprint = ContainerFingerprint {
        adjective: 0,
        operational: 0,
        provenance: 0,
        operational_and: -1,
    };

    /// Construct from OR fields only. `operational_and` defaults to -1
    /// (AND-identity) so callers that only deal with OR fields do not need to
    /// supply it.
    pub fn new(adjective: i64, operational: i64, provenance: i64) -> Self {
        ContainerFingerprint {
            adjective,
            operational,
            provenance,
            operational_and: -1,
        }
    }

    /// Construct with all four fields explicitly set.
    pub fn new_with_and(
        adjective: i64,
        operational: i64,
        provenance: i64,
        operational_and: i64,
    ) -> Self {
        ContainerFingerprint {
            adjective,
            operational,
            provenance,
            operational_and,
        }
    }

    /// Merge two container fingerprints: OR the three OR fields (via
    /// `or_reduce::reduce`, cookbook § 8.5), AND the `operational_and`
    /// fields.
    ///
    /// Callers constructing a delta for `or_into` must set `operational_and`
    /// to the drawer's actual `operationalBitmap` (not -1) to make the AND
    /// fold meaningful. See `or_in` for the canonical call site.
    pub fn merging(&self, other: ContainerFingerprint) -> ContainerFingerprint {
        let lhs = Fingerprint256::new(
            self.adjective as u64,
            self.operational as u64,
            self.provenance as u64,
            0,
        );
        let rhs = Fingerprint256::new(
            other.adjective as u64,
            other.operational as u64,
            other.provenance as u64,
            0,
        );
        let merged = or_reduce::reduce([lhs, rhs]);
        ContainerFingerprint {
            adjective: merged.block0 as i64,
            operational: merged.block1 as i64,
            provenance: merged.block2 as i64,
            operational_and: self.operational_and & other.operational_and,
        }
    }
}
