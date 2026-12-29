use super::DrawerFeatureFlags;

// MARK: - DrawerFeatureFlags: the 12-bit feature region (bits 12–23)

impl DrawerFeatureFlags {
    /// Bit 12 — drawer has one or more file attachments alongside its
    /// `content` field. Attachment storage itself is out of scope for
    /// this rev.
    pub const HAS_ATTACHMENTS: i64 = 1 << 12;

    /// Bit 13 — drawer was captured with or carries voice audio.
    pub const HAS_VOICE: i64 = 1 << 13;

    /// Bit 14 — drawer was captured from or carries an image.
    pub const HAS_IMAGE: i64 = 1 << 14;

    /// Bit 15 — drawer's content contains links (URLs, citations).
    pub const HAS_LINKS: i64 = 1 << 15;

    /// Bit 16 — user-pinned drawer; retrieval surfaces this with
    /// elevated priority regardless of recency.
    pub const IS_PINNED: i64 = 1 << 16;

    /// Bit 17 — keystone drawer per cookbook §7.2.
    /// Keystones anchor a lineage/cluster.
    pub const IS_KEYSTONE: i64 = 1 << 17;

    /// Bit 18 — locked zone, RESERVED for the 1.2 read-only lock
    /// (LOCUSKIT_SPEC § operationalBitmap bit 18). Inert through 1.1: no product writer,
    /// no reader, and no sensitivity meaning. The position stays assigned because a bit is
    /// never reused. The vault-class mark is bit 30 (`IS_VAULT_CLASS`), not
    /// this bit.
    pub const IS_LOCKED_ZONE: i64 = 1 << 18;

    /// Bit 19 — retained assignment with no writer at schema v19.
    ///
    /// Distillation is rendered inline at hydration, so nothing sets this bit.
    /// Every content-clearing path still clears it, and rows written before
    /// schema v19 may carry it set. The position stays assigned because a bit
    /// is never reused.
    /// Wire value: 1 << 19 = 524288 (0x80000).
    pub const HAS_CURRENT_REPRESENTATION: i64 = 1 << 19;

    // ── Vague tier bits (cookbook §2.4.2) ──────────────────────────────────

    /// Bit 20 — this drawer is a consolidated vague item.
    ///
    /// Set iff this drawer was synthesised by `consolidate_transactionally`
    /// from N ≥ 3 constituent episodic drawers. Clear for every ordinary
    /// drawer and every constituent (which carries `REPRESENTED_BY_VAGUE`
    /// instead).
    ///
    /// Wire value: 1 << 20 = 0x100000.
    pub const IS_VAGUE: i64 = 1 << 20;

    /// Bit 21 — this drawer has been absorbed into a vague item.
    ///
    /// Set on each constituent when `consolidate_transactionally` runs.
    /// The default recall tier excludes drawers carrying this bit.
    ///
    /// Wire value: 1 << 21 = 0x200000.
    pub const REPRESENTED_BY_VAGUE: i64 = 1 << 21;

    /// Mask for the `vague_level` 2-bit sub-field (bits 22–23).
    /// Use `VAGUE_LEVEL_SHIFT` to extract. Cap: values 0–2 are defined;
    /// value 3 (0b11) is reserved and treated as 2 at read time.
    /// Wire mask: 0xC00000 (cookbook §2.4.2).
    pub const VAGUE_LEVEL_MASK: i64 = 0xC00000;

    /// Shift for the `vague_level` 2-bit sub-field (bits 22–23).
    pub const VAGUE_LEVEL_SHIFT: i64 = 22;

    /// Mask covering the 12-bit feature region (bits 12–23): 0xFFF000.
    pub const FIELD_MASK: i64 = 0xFFF000;
}
