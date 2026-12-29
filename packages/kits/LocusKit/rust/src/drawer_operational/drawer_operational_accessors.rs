use super::{CaptureChannel, ContentKind, DrawerFeatureFlags};
use crate::drawer::Drawer;
use substrate_kernel::bit_field;

// MARK: - Drawer accessors

impl Drawer {
    /// Decode bits 0–5 of `operational_bitmap` as a `CaptureChannel`.
    /// Returns `Typed` for unrecognised raw values. Cookbook §2.4 6-bit field.
    pub fn capture_channel(&self) -> CaptureChannel {
        CaptureChannel::from_raw(bit_field::extract_field(self.operational_bitmap, 0, 6))
    }

    /// Decode bits 6–11 of `operational_bitmap` as a `ContentKind`.
    /// Returns `Prose` for unrecognised raw values. Cookbook §2.4 6-bit field.
    pub fn content_kind(&self) -> ContentKind {
        ContentKind::from_raw(bit_field::extract_field(self.operational_bitmap, 6, 6))
    }

    /// Decode bits 6–11 of `adjective_bitmap` as an `AdjectiveSensitivity`.
    /// Returns `Secret` for undeclared raw values, so an off-scale row is read
    /// as the most restricted tier (fail closed; see `AdjectiveSensitivity::from_raw`).
    /// Cookbook §2.3 6-bit field. Named `adjective_sensitivity` (not
    /// `sensitivity`) to avoid colliding with the provenance-bitmap
    /// `sensitivity()` accessor.
    pub fn adjective_sensitivity(&self) -> crate::adjectives::AdjectiveSensitivity {
        crate::adjectives::AdjectiveSensitivity::from_raw(bit_field::extract_field(
            self.adjective_bitmap,
            6,
            6,
        ))
    }

    /// Decode bits 6–11 of `adjective_bitmap` UP to the nearest declared tier
    /// at or above the raw (`AdjectiveSensitivity::from_raw_upward`): an
    /// off-tier raw is placed at the tier at or above it, so 1 reads as
    /// `Elevated` and 40 reads as `Secret`. A decision on who may touch or read
    /// a drawer must use this accessor (or a raw-field threshold) so that an
    /// off-tier row is judged at its own tier (LOCUSKIT_SPEC § B-8c).
    /// `adjective_sensitivity` is the downward decode. It sends every undeclared
    /// raw to `Secret`, so it is never less restrictive than this accessor, but
    /// it over-restricts the gap values 1–32. The tombstone, GeniusLocusKit
    /// consolidation and the vague recall hop-1 gate read up. The Rust port has
    /// no community review daemon, so no listing reads up. The ARIA write,
    /// export and federation gates decode downward, which sends undeclared raws
    /// to `Secret` (fail closed) and over-restricts the gap values.
    pub fn adjective_sensitivity_read_up(&self) -> crate::adjectives::AdjectiveSensitivity {
        crate::adjectives::AdjectiveSensitivity::from_raw_upward(bit_field::extract_field(
            self.adjective_bitmap,
            6,
            6,
        ))
    }

    /// Decode bits 18–23 of `adjective_bitmap` as a `Trust`. Returns `Ambient`
    /// for undeclared raw values, so the typed accessor reads an off-scale row
    /// as `Ambient` instead of `Verbatim` (fail closed; see `Trust::from_raw`).
    /// The `Trustworthy` filter reads the raw field and refuses that row either
    /// way. Cookbook §2.3 6-bit field. Lives here alongside
    /// `adjective_sensitivity()`, the other adjective-bitmap accessor.
    pub fn trust(&self) -> crate::adjectives::Trust {
        crate::adjectives::Trust::from_raw(bit_field::extract_field(self.adjective_bitmap, 18, 6))
    }

    /// The feature-flag region of `operational_bitmap` masked to bits
    /// 12–23. Bit positions inside the masked value match the
    /// `DrawerFeatureFlags` constants exactly. Cookbook §2.4.
    pub fn feature_flags(&self) -> i64 {
        self.operational_bitmap & DrawerFeatureFlags::FIELD_MASK
    }

    /// True when every bit of `flag` is set in the operational bitmap. Pass any
    /// of the `DrawerFeatureFlags::HAS_*` / `IS_PINNED` / `IS_KEYSTONE`
    /// / `IS_LOCKED_ZONE` constants, or a bitwise-OR composition: a composed
    /// mask is true only when all of its bits are set. The test is a raw AND
    /// against the whole word, so it also answers for bits outside the feature
    /// region (LOCUSKIT_SPEC § operationalBitmap bit 30).
    pub fn has_feature_flag(&self, flag: i64) -> bool {
        (self.operational_bitmap & flag) == flag
    }

    /// True when bit 19 of `operational_bitmap` is set. No writer sets the
    /// bit at schema v19 (see `DrawerFeatureFlags::HAS_CURRENT_REPRESENTATION`,
    /// cookbook §2.4.1); rows written before v19 may still carry it.
    pub fn has_current_representation(&self) -> bool {
        (self.operational_bitmap & DrawerFeatureFlags::HAS_CURRENT_REPRESENTATION)
            == DrawerFeatureFlags::HAS_CURRENT_REPRESENTATION
    }

    /// True when bit 27 of `operational_bitmap` is set: encoder span rows
    /// exist under the active model for this row's current content. Direct
    /// bitmap read because bit 27 is outside the feature-flags region.
    pub fn is_span_indexed(&self) -> bool {
        (self.operational_bitmap & DrawerFeatureFlags::SPAN_INDEXED) != 0
    }

    /// True when bit 28 is set for the current content and active extractor.
    pub fn are_facts_extracted(&self) -> bool {
        (self.operational_bitmap & DrawerFeatureFlags::FACTS_EXTRACTED) != 0
    }

    /// Bit 29: the active recipe rejected the current content (settled).
    pub fn are_facts_rejected(&self) -> bool {
        (self.operational_bitmap & DrawerFeatureFlags::FACTS_REJECTED) != 0
    }

    /// True when bit 30 of `operational_bitmap` is set: the drawer was
    /// captured by vault import (or copied or consolidated from one). Direct
    /// bitmap read because bit 30 is outside the feature-flags region.
    pub fn is_vault_class(&self) -> bool {
        (self.operational_bitmap & DrawerFeatureFlags::IS_VAULT_CLASS) != 0
    }

    /// True when bit 31 of `operational_bitmap` is set: the drawer was
    /// accepted at some point, so `expunge_gated` refuses it (S-3).
    /// Direct bitmap read because bit 31 is outside the feature-flags
    /// region.
    pub fn was_ever_accepted(&self) -> bool {
        (self.operational_bitmap & DrawerFeatureFlags::EVER_ACCEPTED) != 0
    }

    /// The operational bits a copy of this drawer carries into its new
    /// `CaptureFrame::feature_flags`: the feature region plus the vault-class
    /// bit (`DrawerFeatureFlags::CAPTURE_MASK`). Branch, promote and merge read
    /// this, never `feature_flags()`, so a copied vault drawer stays
    /// vault-class.
    pub fn capture_feature_flags(&self) -> i64 {
        self.operational_bitmap & DrawerFeatureFlags::CAPTURE_MASK
    }
}
