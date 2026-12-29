use super::AdjectiveSensitivity;

impl AdjectiveSensitivity {
    pub fn raw_value(self) -> i64 {
        self as i64
    }

    /// Decode from a raw i64. Returns `AdjectiveSensitivity::Secret` for every
    /// undeclared raw, so a row whose sensitivity is undeclared is treated as
    /// the most restricted tier. Declared raws decode to themselves. The
    /// scale-gapped intermediates (1–15, 17–31, 33–47, 49 and above) are
    /// undeclared and land here; `from_raw_upward` places them in their tier.
    pub fn from_raw(v: i64) -> AdjectiveSensitivity {
        match v {
            0 => AdjectiveSensitivity::Normal,
            16 => AdjectiveSensitivity::Elevated,
            32 => AdjectiveSensitivity::Restricted,
            48 => AdjectiveSensitivity::Secret,
            // Any raw value not matching a defined case fails closed to Secret.
            // Normal would let an undeclared row through every access gate that
            // reads this decode.
            _ => AdjectiveSensitivity::Secret,
        }
    }

    /// Decode a raw bits 6-11 value UP to the nearest declared tier at or
    /// above it: 0 is normal, 1-16 elevated, 17-32 restricted, 33 and above
    /// secret. Decodes that feed a write or an access decision must use this
    /// one (LOCUSKIT_SPEC § 5 B-8c): an off-tier value names no tier, and this decode
    /// places it at the tier at or above it. `from_raw` also fails closed, but
    /// it sends every undeclared value to `Secret`, which over-restricts the gap
    /// values 1–32. For every raw this decode is at most as restrictive as
    /// `from_raw`. Used by the tunnel stamp (`stamped_tunnel`), the
    /// tombstone unlock check on the target and its siblings, and
    /// `Drawer::adjective_sensitivity_read_up`.
    pub fn from_raw_upward(v: i64) -> AdjectiveSensitivity {
        match v {
            i64::MIN..=0 => AdjectiveSensitivity::Normal,
            1..=16 => AdjectiveSensitivity::Elevated,
            17..=32 => AdjectiveSensitivity::Restricted,
            _ => AdjectiveSensitivity::Secret,
        }
    }

    // -------------------------------------------------------------------------
    // Privacy-tier predicates: data-movement privacy tiers.
    //
    // Three predicates record the normative mapping of the four sensitivity
    // values onto the three data-movement privacy tiers. They are mutually
    // exclusive and collectively exhaustive: exactly one is `true` for every
    // variant. They are pure computed functions with no stored fields and no
    // bitmap bits.
    //
    // Tier mapping (four sensitivity values → three tiers):
    //   Normal  (raw  0) → Normal tier  — free bulk export
    //   Elevated(raw 16) → Normal tier  — free bulk export
    //   Restricted(raw 32) → Private tier — bulk requires owner-held key
    //   Secret  (raw 48) → Secret tier  — never rides bulk channels
    // -------------------------------------------------------------------------

    /// `true` for sensitivity values that belong to the **Normal tier**
    /// per data-movement privacy tiers: `Normal` (raw 0) and `Elevated` (raw 16).
    ///
    /// Normal-tier drawers are eligible for free bulk export. VaultKit's
    /// export path consults this predicate to determine whether a drawer
    /// may ride a bulk channel without additional friction.
    pub fn is_bulk_exportable(self) -> bool {
        matches!(self, AdjectiveSensitivity::Normal | AdjectiveSensitivity::Elevated)
    }

    /// `true` for sensitivity values that belong to the **Private tier**
    /// per data-movement privacy tiers: `Restricted` (raw 32).
    ///
    /// Private-tier drawers require an owner-held key at execution time before
    /// participating in bulk operations. By default
    /// they are excluded from bulk export; an explicit scope option in VaultKit
    /// may include them when the key ceremony is satisfied.
    pub fn requires_owner_key_for_bulk(self) -> bool {
        matches!(self, AdjectiveSensitivity::Restricted)
    }

    /// `true` for sensitivity values that belong to the **Secret tier**
    /// per data-movement privacy tiers: `Secret` (raw 48).
    ///
    /// Secret-tier drawers never ride bulk channels under any scope option.
    /// VaultKit's export path must reject secret-tier drawers regardless of
    /// any other scope configuration.
    pub fn is_excluded_from_bulk(self) -> bool {
        matches!(self, AdjectiveSensitivity::Secret)
    }
}
