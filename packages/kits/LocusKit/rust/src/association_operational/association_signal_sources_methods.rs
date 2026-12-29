use super::AssociationSignalSources;

impl AssociationSignalSources {
    /// Bit 0 — the two rows were recalled together.
    pub const CO_RECALL: AssociationSignalSources = AssociationSignalSources(1 << 0);
    /// Bit 1 — the two rows were confirmed together.
    pub const CO_CONFIRMED: AssociationSignalSources = AssociationSignalSources(1 << 1);
    /// Bit 2 — paired by a dreaming pass.
    pub const DREAM_PAIRING: AssociationSignalSources = AssociationSignalSources(1 << 2);
    /// Bit 3 — paired by vector similarity.
    pub const VECTOR_SIMILARITY: AssociationSignalSources = AssociationSignalSources(1 << 3);
    /// Bit 4 — the rows share an entity.
    pub const SHARED_ENTITY: AssociationSignalSources = AssociationSignalSources(1 << 4);
    /// Bit 5 — asserted explicitly by a human.
    pub const EXPLICIT_HUMAN: AssociationSignalSources = AssociationSignalSources(1 << 5);
    /// Bit 6 — paired by fingerprint similarity.
    pub const FINGERPRINT_SIMILARITY: AssociationSignalSources = AssociationSignalSources(1 << 6);
    /// Bit 7 — the pairing crosses estates.
    pub const CROSS_ESTATE: AssociationSignalSources = AssociationSignalSources(1 << 7);
    /// Bit 8 — the pairing crosses tiers.
    pub const CROSS_TIER: AssociationSignalSources = AssociationSignalSources(1 << 8);
    /// Bit 9 — derived from an action outcome.
    pub const ACTION_OUTCOME: AssociationSignalSources = AssociationSignalSources(1 << 9);

    /// Mask covering the assigned bits 0–11 (bits 10–11 reserved).
    pub const MASK: i64 = 0xFFF;

    /// The raw masked bits.
    pub fn raw_value(self) -> i64 {
        self.0
    }

    /// True when every bit of `other` is set in `self`.
    pub fn contains(self, other: AssociationSignalSources) -> bool {
        self.0 & other.0 == other.0
    }
}
