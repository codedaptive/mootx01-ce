use super::DrawerFeatureFlags;
use crate::drawer::Drawer;
use substrate_kernel::bit_field;

// MARK: - Drawer state accessors

impl Drawer {
    // ── Vague tier accessors (cookbook §2.4.2) ──────────────────────────

    /// True when bit 20 of `operational_bitmap` is set, indicating this
    /// drawer is a consolidated vague item (cookbook §2.4.2).
    pub fn is_vague(&self) -> bool {
        (self.operational_bitmap & DrawerFeatureFlags::IS_VAGUE) != 0
    }

    /// True when bit 21 of `operational_bitmap` is set, indicating this
    /// drawer has been absorbed into a vague item (cookbook §2.4.2).
    pub fn represented_by_vague(&self) -> bool {
        (self.operational_bitmap & DrawerFeatureFlags::REPRESENTED_BY_VAGUE) != 0
    }

    /// Nesting depth of this drawer in the vague hierarchy, decoded from
    /// bits 22–23 of `operational_bitmap` (cookbook §2.4.2).
    ///
    /// Returns `0`–`2`. Value `3` (reserved) is clamped to `2`.
    pub fn vague_level(&self) -> u8 {
        let raw = ((self.operational_bitmap & DrawerFeatureFlags::VAGUE_LEVEL_MASK)
            >> DrawerFeatureFlags::VAGUE_LEVEL_SHIFT) as u8;
        raw.min(2) // cap at 2: value 3 is reserved, treat as 2
    }

    /// True when bit 24 of `operational_bitmap` is set, indicating the
    /// adjective state field has overflowed its 6-bit allotment per
    /// cookbook §2.9 (state-extension growth budget).
    pub fn state_extension_active(&self) -> bool {
        bit_field::extract_flag(self.operational_bitmap, 24)
    }

    /// True when bit 25 of `operational_bitmap` is set, indicating the
    /// drawer belongs to a lineage cluster per cookbook §2.4.
    pub fn lineage_clustering_active(&self) -> bool {
        bit_field::extract_flag(self.operational_bitmap, 25)
    }

    // ── Anomalous flag (bit 26, anomalous-flag recall prefilter) ───────

    /// True when bit 26 of `operational_bitmap` is set, indicating this
    /// drawer is a low-cohesion outlier in its room (cookbook §2.4, LOCUSKIT_INTERFACE, Anomalous-flag write primitive).
    ///
    /// Computed and maintained by GeniusLocusKit's anomaly-flag sweep.
    /// Bit 26 is above the feature-flags region (bits 12–23) so
    /// `has_feature_flag(DrawerFeatureFlags::IS_ANOMALOUS)` also works,
    /// but this named accessor is preferred for readability.
    pub fn is_anomalous(&self) -> bool {
        // Reads the raw bitmap: bit 26 is outside the feature_flags() region.
        (self.operational_bitmap & DrawerFeatureFlags::IS_ANOMALOUS) != 0
    }


    // -------------------------------------------------------------------------
    // Adjective-bitmap axis accessors. `adjective_sensitivity()` and `trust()`
    // are in `drawer_operational_accessors.rs`; the remaining axes follow.
    // -------------------------------------------------------------------------

    /// Decode bits 0–5 of `adjective_bitmap` as a `State`. Returns `Rejected`
    /// for undeclared raw values. Rejected is outside the believed set, so the
    /// typed accessor never reads a row with an undeclared state as current
    /// belief (fail closed; see `State::from_raw`). The recall filters in
    /// `bitmap_evaluator.rs` read the same way, so an undeclared raw in 4–15
    /// matches no cluster filter (LOCUSKIT_SPEC § B-8c). Cookbook §2.3 6-bit field.
    pub fn state(&self) -> crate::adjectives::State {
        crate::adjectives::State::from_raw(bit_field::extract_field(self.adjective_bitmap, 0, 6))
    }

    /// Decode bits 12–17 of `adjective_bitmap` as an `AdjectiveExportability`.
    /// Returns `Private` for unrecognised raw values — non-exportable is the
    /// safe fallback for an unknown encoding. Cookbook §2.3 6-bit field.
    pub fn exportability(&self) -> crate::adjectives::AdjectiveExportability {
        crate::adjectives::AdjectiveExportability::from_raw(bit_field::extract_field(
            self.adjective_bitmap,
            12,
            6,
        ))
    }

    /// True when the row sits in Cluster A (active / becoming) per cookbook
    /// §2.3 — `Active`, `Pending`, `Contested`, or `Accepted`. Accepted is
    /// audit-grade becoming-true belief, still movable along its cookbook
    /// §9.3 edges.
    ///
    /// Mathematically equivalent to `(state.raw_value() >> 4) & 0x3 == 0`.
    pub fn is_currently_believed(&self) -> bool {
        self.state().is_cluster_a()
    }

    /// True when the row sits in Cluster B (superseded / historical) per
    /// cookbook §2.3 — `Superseded`, `Decayed`, `Withdrawn`, or `Expired`.
    ///
    /// Mathematically equivalent to `(state.raw_value() >> 4) & 0x3 == 1`.
    pub fn is_knew_past(&self) -> bool {
        matches!(
            self.state(),
            crate::adjectives::State::Superseded
                | crate::adjectives::State::Decayed
                | crate::adjectives::State::Withdrawn
                | crate::adjectives::State::Expired
        )
    }

    /// True when the row sits in Cluster C (terminal) per cookbook §2.3 —
    /// `Rejected` or `Tombstoned`. Cluster C is "externally rejected /
    /// removed," not merely "no further transitions." `Accepted` is in
    /// `is_currently_believed`, not here.
    ///
    /// Mathematically equivalent to `(state.raw_value() >> 4) & 0x3 == 2`.
    pub fn is_terminal(&self) -> bool {
        matches!(
            self.state(),
            crate::adjectives::State::Rejected | crate::adjectives::State::Tombstoned
        )
    }

    // dreaming_recalc_required() and sealed() are defined in `drawer/drawer_adjective_bits.rs`, on the
    // adjective axis. They live there to avoid a duplicate definition across
    // two `impl Drawer` blocks in the same crate.
    // See `Drawer::dreaming_recalc_required()` and `Drawer::sealed()`.
}
