use super::DrawerFeatureFlags;

// MARK: - DrawerFeatureFlags: bits 26–31 and the composed masks

impl DrawerFeatureFlags {
    // ── Anomalous flag (recall prefilter) ──────────────────────────────

    /// Bit 26 — drawer is a low-cohesion outlier in its room, computed by
    /// the anomaly-flag maintenance sweep in GeniusLocusKit (LOCUSKIT_INTERFACE, Anomalous-flag write primitive).
    ///
    /// Set/cleared by `Estate::set_anomalous_flag` during the room-cohesion
    /// sweep: drawers whose shingle-similarity z-score against room peers
    /// falls below the anomaly threshold get this flag set; all others are
    /// cleared. Requires ≥ 3 drawers in the room for z-score stability.
    ///
    /// NOTE: bit 26 is above the 12-bit feature-flags region (bits 12–23).
    /// `has_feature_flag(IS_ANOMALOUS)` works via direct bitwise AND, but
    /// the `feature_flags()` masked accessor will NOT reflect this bit.
    /// Use `is_anomalous()` to test this bit.
    ///
    /// Wire value: 1 << 26 = 67108864 (0x4000000).
    pub const IS_ANOMALOUS: i64 = 1 << 26;

    /// Bit 27 — at least one encoder span row exists in `vectors` under the
    /// ACTIVE encoder model for this row's current `content_hash`.
    ///
    /// Set by the span-encode duty (`Estate::set_span_indexed_at`) after a
    /// successful `write_span_vectors`. Cleared by every content write (the
    /// same statement that bumps `content_hash`, through
    /// `CLEARED_ON_CONTENT_WRITE`) and by `EncoderModelStore::activate`,
    /// which clears it estate-wide so the duty re-encodes under the new
    /// model. A clear bit IS the duty's work-item predicate
    /// (`span_index_debt_batch`).
    ///
    /// NOTE: bit 27 is above the 12-bit feature-flags region (bits 12–23);
    /// `feature_flags()` will not reflect it. Use `is_span_indexed()`.
    ///
    /// Wire value: 1 << 27 = 134217728 (0x8000000).
    pub const SPAN_INDEXED: i64 = 1 << 27;

    /// Bit 28 — distilled fact extraction settled for the current content
    /// under the active recipe. Zero extracted facts is a settled result.
    pub const FACTS_EXTRACTED: i64 = 1 << 28;

    /// Bit 29 — the active recipe rejected this drawer's current content.
    /// Always set together with bit 28: a rejection is settled for the recipe,
    /// and the row is the rejected corpus for analysis (the checkpoint row
    /// keeps the reason). Cleared with bit 28 by content writes and recipe
    /// activation. Wire value: 1 << 29.
    pub const FACTS_REJECTED: i64 = 1 << 29;

    /// Bit 30 — vault-class drawer: captured by vault import
    /// (LOCUSKIT_SPEC § operationalBitmap bit 30).
    /// Written by vault-kit's `make_capture_frame` on every frame
    /// a vault import builds, and by the `mootx01 upgrade` vault-class step for
    /// drawers imported before. Its one reader is the Jev judge's sensitivity
    /// gate (GeniusLocusKit `source_access`): a vault-class drawer's text never
    /// leaves the device for the cloud judge.
    ///
    /// Lifetime (grow-only): not in `CLEARED_ON_CONTENT_WRITE`, so an edit
    /// keeps it; a gated operational write keeps a held bit and sets it on a
    /// stored row the vault-import rule matches (`mutate_operational`); branch,
    /// promote and merge copies keep it (`Drawer::capture_feature_flags`); a
    /// consolidated (vague) drawer carries it when any input is vault-sourced
    /// (`Drawer::is_vault_sourced`); sync carries it, the inbound seam never
    /// lets a peer clear a held mark and sets it on a drawer the rule matches
    /// (`inbound_sync`). It has its own write-gate vocabulary slot
    /// (`vault_class`), so the sealed capture event records it.
    ///
    /// NOTE: bit 30 is above the 12-bit feature-flags region (bits 12–23);
    /// `feature_flags()` will not reflect it. Use `is_vault_class()`.
    ///
    /// Wire value: 1 << 30 = 1073741824 (0x40000000).
    pub const IS_VAULT_CLASS: i64 = 1 << 30;

    /// Operational bit 31: the drawer was accepted at some point.
    /// LOCUSKIT_SPEC § S-3: a drawer that was ever accepted is never
    /// expunged, so contesting, superseding or withdrawing it does not open the
    /// erase. `expunge_gated` reads this bit together with the row's audit
    /// trail, which covers rows accepted before the bit existed.
    ///
    /// Lifetime (sticky): the drawer state writer (`mutate_state`) sets it, as
    /// a second write in the same gate admission, whenever the prior or the new
    /// state is accepted, so the sealed event records it. It has its own
    /// write-gate vocabulary slot (`ever_accepted`,
    /// `vocabulary::ever_accepted_slot()`), and a gated operational write
    /// (`mutate_operational`) writes a held bit back as 1. It is not in
    /// `CLEARED_ON_CONTENT_WRITE` (an edit keeps it) nor in `CAPTURE_MASK` (a
    /// copy is a new row that was never accepted). Sync carries it: the inbound
    /// seam keeps a held bit and sets it on a drawer whose incoming or stored
    /// state is accepted (`inbound_sync`).
    ///
    /// NOTE: outside the 12-23 region; use `Drawer::was_ever_accepted()`.
    ///
    /// Wire value: 1 << 31 = 2147483648 (0x80000000).
    pub const EVER_ACCEPTED: i64 = 1 << 31;

    pub const SUBJECT_NOT_SUBJECT: i64 = 1 << 32;

    /// The operational bits the capture seam keeps from a frame's
    /// `feature_flags`, and that every drawer copy (branch, promote, merge)
    /// carries: the 12-bit feature region (`FIELD_MASK`) plus the vault-class
    /// bit 30. Bits 26–29 are derived signals their own duties write, so a
    /// frame never sets them.
    pub const CAPTURE_MASK: i64 = Self::FIELD_MASK | Self::IS_VAULT_CLASS;

    pub const CLEARED_ON_CONTENT_WRITE: i64 = Self::HAS_CURRENT_REPRESENTATION
        | Self::SPAN_INDEXED | Self::FACTS_EXTRACTED | Self::FACTS_REJECTED | Self::SUBJECT_NOT_SUBJECT;
}
