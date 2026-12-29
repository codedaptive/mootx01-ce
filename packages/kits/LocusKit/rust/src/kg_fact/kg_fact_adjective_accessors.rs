use super::*;

impl KGFact {
    /// Decode bits 18–23 of `adjective_bitmap` as a `Trust` (6-bit field,
    /// cookbook §2.3 / §5.5 — shared with Drawer). Returns `Trust::Ambient`
    /// for undeclared raw values, so the typed accessor reads an off-scale fact
    /// as `Ambient` instead of `Verbatim`. The `Trustworthy` filter reads the raw
    /// field and refuses that fact either way. This matches `Drawer::trust` in
    /// `drawer_operational/drawer_operational_accessors.rs`.
    ///
    /// The four-axis adjective bitmap is shared with `Drawer`; `KGFact`
    /// exposes all four axes (`state`, `adjective_sensitivity`,
    /// `exportability`, `trust`) so a fact can be filtered by the same
    /// retrieval-layer predicates as its source drawer. The encoding and
    /// fail-closed decodes match the `Drawer` accessors in
    /// the `drawer_operational/` and `drawer/drawer_adjective_bits.rs` files exactly.
    pub fn trust(&self) -> Trust {
        // Cookbook §2.3: trust at bits 18-23.
        Trust::from_raw(bit_field::extract_field(self.adjective_bitmap, 18, 6))
    }

    /// Decode bits 0–5 of `adjective_bitmap` as a `State`. Returns
    /// `State::Rejected` for undeclared raw values. Rejected is outside the
    /// believed set, so the typed accessor never reads a fact with an undeclared
    /// state as current belief (fail closed; see `State::from_raw`). Cookbook §2.3
    /// 6-bit field.
    pub fn state(&self) -> State {
        // Cookbook §2.3: state at bits 0–5 of adjective_bitmap.
        State::from_raw(bit_field::extract_field(self.adjective_bitmap, 0, 6))
    }

    /// Decode bits 6–11 of `adjective_bitmap` as an `AdjectiveSensitivity`.
    /// Returns `AdjectiveSensitivity::Secret` for undeclared raw values, so an
    /// off-scale fact is read as the most restricted tier (fail closed; see
    /// `AdjectiveSensitivity::from_raw`). Cookbook §2.3 6-bit field. Named `adjective_sensitivity` (not `sensitivity`) to
    /// match the `Drawer` convention and stay unambiguous about which
    /// bitmap axis is read.
    pub fn adjective_sensitivity(&self) -> AdjectiveSensitivity {
        // Cookbook §2.3: adjective sensitivity at bits 6–11 of adjective_bitmap.
        AdjectiveSensitivity::from_raw(bit_field::extract_field(self.adjective_bitmap, 6, 6))
    }

    /// Decode bits 12–17 of `adjective_bitmap` as an `AdjectiveExportability`.
    /// Returns `AdjectiveExportability::Private` for unrecognised raw values —
    /// non-exportable is the safe fallback for an unknown encoding. Cookbook
    /// §2.3 6-bit field.
    pub fn exportability(&self) -> AdjectiveExportability {
        // Cookbook §2.3: exportability at bits 12–17 of adjective_bitmap.
        AdjectiveExportability::from_raw(bit_field::extract_field(self.adjective_bitmap, 12, 6))
    }
}
